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

1. **No `proto`.** It defines its own types (`Login`, `Branch`,
   `CredentialsNeeded`, `CredentialsReason`, one outcome enum per
   operation). The server converts them to proto types. The orphan rule
   doesn't allow `From` impls in the server, which owns neither side, so
   the conversions are plain functions in one server module.
2. **No async, no axum, no tokio.** Its functions are synchronous, like
   git2 itself. The caller decides where they run.
3. **Cancellation comes in as `&AtomicBool`**, checked at libgit2's
   callbacks. `CancelOnDrop` stays in the server, because it exists only
   because axum drops a handler's future when the client goes away.
4. **Its own error type, `GitError`**, with a `Cancelled` variant so
   callers don't match on a message string. `ServerError::Git` wraps it.
5. **Shared remote setup.** One helper builds the `RemoteCallbacks`
   (credentials, certificate check, cancellation), and every operation that
   talks to a remote uses it.
6. **Credentials are never logged**, and `Login` doesn't derive `Debug`.

`RepoUrl` and `Transport` stay in `common`, because the client uses them too.

## Consequences

- Git logic can be tested without HTTP or protobuf. The `sign_in` and
  `agent_status` tests move with the code.
- A new operation is a module in `git-ops`, plus a handler and a conversion
  in the server. Changing the wire format doesn't touch `git-ops`.
- `git2`, and with it libgit2 and libssh2, is a dependency of `git-ops`
  only. The license notices still apply to the server binary that links it.
- Cost: types that exist in both `git-ops` and `proto` have to be mapped,
  and adding a field means changing both. The duplication is deliberate.
  It keeps git logic separate from the wire format.

## Alternatives considered

- **Keep git in the server.** Least work now, but it gets worse with every
  operation, and git logic stays coupled to axum and proto.
- **`git-ops` depends on `proto`.** No mapping code, but the wire format
  leaks into the git layer, and a proto change ripples into git code.
- **Put git in `common`.** `common` is shared with the client, which would
  then link libgit2 for nothing.
