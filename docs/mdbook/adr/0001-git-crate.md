# 1. Move git work into its own crate

- Status: Proposed
- Date: 2026-12-04

## Context

The server answers `POST /get-branches` by asking the remote for its
branches with libgit2. That work lives in the server crate:

- `remote_branches.rs` connects to the remote and lists its heads.
- `sign_in.rs` answers libgit2's credential requests: a login or git's
  credential helper over HTTPS, the SSH agent over SSH.
- `agent/` asks the SSH agent itself why a sign-in failed, since libgit2
  can't tell "no agent" from "no keys" from "keys refused".

More git operations are coming (fetch, clone, and others). Each one that
talks to a remote needs the same sign-in, certificate check and
cancellation. Left in the server, that logic gets mixed with HTTP handling.
It would also be tied to the wire types: `remote_branches` returns
`proto::GetBranchesOutcome`, and `SignIn` builds `proto::CredentialsNeeded`.

## Decision

Add a workspace crate, `git-ops`, that does the git work and nothing else.

Each crate has one job:

- `client` does client things: the CLI, prompting for a login, talking to
  the server.
- `server` does server things: routes, decoding requests, validation,
  running blocking work off the async threads, cancelling when the client
  goes away, mapping errors to HTTP statuses, and converting results to
  proto types.
- `git-ops` does git things: operations on repositories and remotes, signing
  in, and diagnosing the SSH agent.

Dependencies:

    client  → common, proto, axum-interprocess
    server  → common, proto, axum-interprocess, git-ops
    git-ops → common, git2

Rules for `git-ops`:

1. **No `proto`.** Its types are git-shaped; proto's are comms-shaped.
   It defines its own (`Login`, `Branch`, `BranchName`, `ObjectId`,
   `CredentialsNeeded`, `RemoteOutcome<T>`), validated where they are
   made, and the server converts them to proto types. A branch name is
   valid by git's rules and an object ID is a full ID, while on the wire
   both are strings. `CredentialsNeeded` is an enum whose variants carry
   only what is known in that case (an SSH agent's location only for SSH),
   while the wire has a reason plus an optional field. The orphan rule doesn't allow
   `From` impls in the server, which owns neither side, so the conversions
   are plain functions in one server module, `proto_convert`.
   Every operation that talks to a remote can stop at "credentials
   needed", so they share one generic outcome,
   `RemoteOutcome<T> { Done(T), CredentialsNeeded(..) }`, instead of an
   enum each. The server converts `CredentialsNeeded` once, plus each
   operation's payload.
2. **No async, no axum, no tokio.** Its functions are synchronous, like
   git2 itself. The caller decides where they run.
3. **Cancellation comes in as `&AtomicBool`**, checked at libgit2's
   callbacks. `CancelOnDrop` stays in the server, because it exists only
   because axum drops a handler's future when the client goes away.
4. **Its own error type, `GitError`**, with one variant per kind of
   failure (`InvalidObjectId`, `InvalidBranchName`, `InvalidRemote`,
   `Connect`, `ReadRefs`, `Cancelled`), so
   callers match on a variant instead of a message string. libgit2's class
   and code go into the message, so `git2` types stay out of the API.
   `GitError` is not `#[non_exhaustive]`: the server matches it
   exhaustively to pick an HTTP status, so a new variant fails to compile
   until it has one. `ServerError::Git` wraps it, and the error response
   carries git-ops' location, where the failure happened.
5. **Shared remote setup.** `RemoteAccess` builds the `RemoteCallbacks`
   (credentials, certificate check, transfer progress, cancellation), and
   every operation that talks to a remote uses it. When a call to the
   remote fails, `RemoteAccess::stopped` says whether the cause was on this
   side (cancelled, or credentials needed) before the operation reports the
   libgit2 error itself.
6. **Credentials are never logged or copied.** `Login` doesn't derive
   `Debug`: its `Debug` leaves the password out, and only git-ops can read
   the password. It isn't `Clone` or `PartialEq` either: a secret is moved,
   never copied or compared.
7. **The SSH agent diagnosis lives here only because sign-in uses it.**
   It speaks the SSH agent protocol, not git, and can move out if anything
   else needs it.

The server keeps one helper of its own, `run_cancellable`, which every
handler that does git work uses: it holds the `CancelOnDrop` guard, runs
the work with `spawn_blocking`, carries the request's span onto the
blocking thread, and maps a failed task to `ServerError::Task`. A handler
is left with decode, validate, run, convert.

Remote operations are free functions for now: there is one, and it takes
two optional arguments. When a second remote operation arrives (fetch),
they move to a builder (`Remote::at(&url).login(..).cancelled_by(..)`),
whose shape is then known from two callers rather than guessed from one.

`RepoUrl` and `Transport` stay in `common`, because the client uses them too.

## Consequences

- Git logic can be tested without HTTP or protobuf. The `sign_in` and
  `agent_status` tests move with the code. Local operations can be tested
  against bare repositories in a temporary folder.
- A new operation is a module in `git-ops`, plus a handler and a conversion
  in the server. Changing the wire format doesn't touch `git-ops`.
- `git2`, and with it libgit2 and libssh2, is a dependency of `git-ops`
  only. The license notices still apply to the server binary that links it.
- Cost: types that exist in both `git-ops` and `proto` have to be mapped,
  and adding a field means changing both. The duplication is deliberate:
  it keeps git logic separate from the wire format, and the two shapes
  already differ (validated names and IDs against strings, an enum against
  a reason plus an optional field).

## Alternatives considered

- **Keep git in the server.** Least work now, but it gets worse with every
  operation, and git logic stays coupled to axum and proto.
- **`git-ops` depends on `proto`.** No mapping code, but the wire format
  leaks into the git layer, and a proto change ripples into git code.
- **Put git in `common`.** `common` is shared with the client, which would
  then link libgit2 for nothing.
