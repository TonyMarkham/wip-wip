# wip-wip

The backbone of a Git GUI in the spirit of GitKraken. `git-ops` and the
server are the backbone; the client is a CLI for exercising the server and
git-ops, and for prototyping features before they get a UX.

## Working agreement

- **Design decisions are Tony's.** Crate boundaries, types, API shape,
  names, module layout and what goes on the wire: set out the options and
  their trade-offs, say which you'd pick and why, then wait for a decision.
  Build only what was decided.
- **Mechanical work, just do it:** carrying out a decided change, fixing a
  failing check, moving files to an approved layout. If a design question
  comes up partway, stop and ask instead of picking.
- **Finish each step green before proposing the next.** Ideas you have
  along the way go in your report as a list, not into the code.
- **Write project files only when asked.** Otherwise show the code in
  chat; Tony applies it.
- **Don't save memories.**
- **No question buttons.** Never use the AskUserQuestion tool, and never
  end a message with a question on a line of its own, which the app turns
  into buttons. Ask questions in ordinary sentences inside the message.
- **No byline on commits.** Commit messages never carry a
  `Co-Authored-By` line or any other attribution.

## Crates

Each crate has one job. See `docs/mdbook/adr/0001-git-crate.md` for why.

| Crate | Job |
|---|---|
| `git-ops` | git work only: operations on repositories and remotes, signing in, diagnosing the SSH agent |
| `server` (binary `wip-wip-server`) | routes, decoding and validating requests, running git work off the async threads, cancelling when the client goes away, HTTP statuses, converting to proto |
| `client` | the CLI: asks the server, prompts for a login, prints |
| `proto` | the `.proto` schema and the code generated from it |
| `common` | hand-written Rust the client and server share: socket, state folder, starting the server, routes, `RepoUrl` |
| `axum-interprocess` | axum and hyper over a local socket (named pipe on Windows, Unix socket elsewhere) |

    client  → common, proto, axum-interprocess
    server  → common, proto, axum-interprocess, git-ops
    git-ops → common, git2

## Rules that keep that shape

- `git-ops` never depends on `proto`, tokio or axum. Its types are
  git-shaped, proto's are comms-shaped; the server converts between them
  in `routes/proto_convert.rs`.
- Parse, don't validate: `ObjectId`, `BranchName`, `RefName`, `RemoteName`
  and `RepoPath` are checked when made, then trusted.
- Data is the data; a display is a view of it. An `ObjectId` is always the
  full ID; a short ID is only ever a way of showing one.
- Every operation that talks to a remote goes through `RemoteAccess`
  (sign-in, certificate check, cancellation) and returns
  `RemoteOutcome<T>`, so "credentials needed" is an answer, not an error.
- `GitError` is matched exhaustively by the server to pick a status, so a
  new variant won't compile until it has one.
- Layout: the server keeps handlers in `routes/` and blocking work in
  `blocking/`; the client keeps commands in `commands/` and login handling
  in `sign_in/`. A new operation is an `impl` block in `git-ops/src/ops/`,
  a handler plus a route in the server, and a command in the client.

## Code style

Follow the `rust-standards` skill, with one difference: there is no
`clippy.toml`, so `unwrap`, `expect` and `panic!` are denied in tests too.
Tests return `Result` and use `?`.

## Checks

Run from the repo root before calling Rust work done:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets --no-deps -- -D warnings
    cargo test --workspace
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

A new dependency also needs `just deny` and a row in DEV.md's dependency
table. `just confidence` runs fmt, check, clippy, test, build and release.

## Things that bite

- One server runs per user and holds a lock. While it runs, Windows
  locks `target/release/wip-wip-server.exe`, so a release build fails.
  Ask before stopping it.
- A newly built client can't talk to an older running server about
  routes the old one doesn't have; stop and restart the server.
- Keep every text file valid UTF-8. A single Windows-1252 byte made
  `DEV.md` render as mojibake in Zed.
- `DEV.md` covers dependencies, licences, and SSH and HTTPS setup; ADRs
  live in `docs/mdbook/adr/`.
