# Developer notes

## Dependencies

Every version and feature is declared once, in `[workspace.dependencies]`
in the root `Cargo.toml`. Member crates use `{ workspace = true }`.

**Status:** *in use* means the dependency is declared in the workspace
today. *planned* means it is part of the `get-branches` / `health` work
and is not added yet.

### Rust crates

| Crate | Version | Features | Licence | Used by | Purpose | Status |
|---|---|---|---|---|---|---|
| `axum` | 0.8.9 | default | MIT | server | HTTP routes (`GET /health`, `POST /get-branches`) | in use (declared, not yet used in code) |
| `axum-extra` | 0.12.6 | `protobuf` | MIT | server | `Protobuf<T>` request/response type | planned |
| `hyper` | 1.13.0 | `client`, `http1` | MIT | client, axum-interprocess | client side of HTTP over the pipe/socket | planned |
| `hyper-util` | 0.1.21 | `tokio` | MIT | client, axum-interprocess | `TokioIo` adapter between tokio IO and hyper | planned |
| `tokio` | 1.54.1 | runtime + macros | MIT | server, client, axum-interprocess | async runtime | planned |
| `interprocess` | 2.4.11 | `tokio` (planned) | 0BSD OR Apache-2.0 | common, server, client, axum-interprocess | named pipe (Windows) / Unix domain socket (Linux, macOS) | in use |
| `git2` | 0.21.0 | `ssh` | MIT OR Apache-2.0 | server | lists a remote's branches over SSH | planned |
| `prost` | 0.14.6 | default | Apache-2.0 | proto, server, client | protobuf encode/decode | planned |
| `prost-build` | 0.14.6 | — | Apache-2.0 | proto (build-dependency) | generates Rust types from the `.proto` | planned |
| `protox` | 0.10.0 | — | MIT OR Apache-2.0 | proto (build-dependency) | pure-Rust protobuf compiler, so no `protoc` install is needed | planned |
| `tracing` | 0.1.44 | — | MIT | all crates | logging facade | planned |
| `tracing-subscriber` | 0.3.23 | `env-filter` | MIT | server, client (binaries only) | log output, filtered by `RUST_LOG` | planned |
| `thiserror` | 2.0.21 | — | MIT OR Apache-2.0 | all crates | per-crate error enums | in use (declared, not yet used in code) |
| `error-location` | 0.1.0 | — | MIT | all crates | `ErrorLocation` carried by every error variant | in use (declared, not yet used in code) |
| `clap` | 4.6.10 | — | MIT OR Apache-2.0 | client, server | argument parsing | in use (declared, not yet used in code) |
| `libc` | 0.2.191 | — | MIT OR Apache-2.0 | common (Unix) | `setsid` for detaching the server | in use |
| `widestring` | 1.2.1 | — | MIT OR Apache-2.0 | common (Windows) | UTF-16 SDDL string for the pipe's security descriptor | in use |

Notes:

- `git2` 0.21 has no default features (it used to default to
  `ssh` + `https`). SSH must be enabled with `features = ["ssh"]`.
- `axum-extra` 0.12.6 depends on `axum` 0.8.9 and `prost` 0.14, which
  match the versions above.

### Native C libraries built into the binaries

`git2` compiles C code into the server binary. Crate metadata only shows
the Rust crates' licences, so these are tracked by hand.

| Library | Comes from | Licence | Platforms |
|---|---|---|---|
| libgit2 1.9.x | `libgit2-sys` 0.18.8 | GPLv2 **with linking exception** | all |
| zlib | bundled with libgit2 / `libz-sys` | Zlib | all |
| PCRE2 + sljit | bundled with libgit2 | BSD-style | all |
| winhttp definition files | bundled with libgit2 | LGPL | Windows only |
| libssh2 | `libssh2-sys` 0.3.4 | BSD-3-Clause | all |
| OpenSSL | `openssl-sys` 0.9.x (libssh2's crypto backend) | Apache-2.0 (OpenSSL 3) | Linux, macOS only. Windows uses WinCNG |

The full licence texts are in `libgit2/COPYING` inside the `libgit2-sys`
crate and `libssh2/COPYING` inside the `libssh2-sys` crate.

## Licence policy

Dependencies must be MIT or Apache-2.0 unless the owner approves an
exception.

**Approved exceptions** (approved 2026-12-03, on condition that licence
documentation is shipped with the binaries):

- libgit2 (GPLv2 with linking exception) and its bundled zlib, PCRE2,
  sljit and winhttp definition files
- libssh2 (BSD-3-Clause)

`interprocess` is dual-licensed 0BSD OR Apache-2.0. It is used under
Apache-2.0, so it needs no exception.

The linking exception allows the libgit2-linked binaries to be shipped
under this project's MIT licence with no source-disclosure obligation.
The BSD, Zlib, MIT and Apache-2.0 licences all require their notices to
ship with the binaries. That is what `THIRD-PARTY-NOTICES.md` is for.

## Licence tooling

| Tool | Version | Licence | Job |
|---|---|---|---|
| `cargo-about` | 0.9.3 | MIT OR Apache-2.0 | generates `THIRD-PARTY-NOTICES.md` from crate metadata |
| `cargo-deny` | 0.22.3 | MIT OR Apache-2.0 | fails the check when a dependency's licence isn't allowed |

Install:

```powershell
cargo install --locked cargo-about --features cli
cargo install --locked cargo-deny
```

`cargo-about` 0.9 only installs its command with `--features cli`.
Without it, `cargo install` builds the crate, installs nothing, and
only prints a warning.

Planned files:

- `about.toml` + template: `cargo-about` configuration. The libgit2 and
  libssh2 `COPYING` texts are appended, because `cargo-about` can't see
  bundled C code.
- `THIRD-PARTY-NOTICES.md`: generated, never edited by hand, shipped
  with every binary.
- `deny.toml`: allows MIT and Apache-2.0 plus the approved exceptions
  above, each with its reason.

## Build prerequisites

- Stable Rust toolchain, edition 2024.
- A C compiler, for libgit2 and libssh2: MSVC Build Tools on Windows,
  `cc`/`clang` on Linux and macOS.
- Linux and macOS: OpenSSL development files (for example `libssl-dev` +
  `pkg-config`) for libssh2.
- No `protoc` install is needed: `protox` compiles the `.proto` files.

## SSH setup for `get-branches`

The server reads branches over SSH using your **SSH agent**. The private
key never passes through the client or the server.

1. The SSH agent must be running with your key loaded:
   `ssh-add -l` lists the key.
2. The public key must be registered on GitHub under
   **Settings → SSH and GPG keys** (type: Authentication Key). GitHub
   rejects unregistered keys even for public repos.
3. `github.com` must be in `~/.ssh/known_hosts`: running
   `ssh -T git@github.com` once and answering `yes` adds it. libgit2
   checks this file and refuses unknown hosts.
4. libgit2 doesn't read `~/.ssh/config`, so host aliases and
   `IdentityFile` lines there don't apply.

Finding the agent:

- **Windows:** fixed pipe `\\.\pipe\openssh-ssh-agent`.
- **Linux / macOS:** the `SSH_AUTH_SOCK` environment variable, which
  the server inherits from the client that started it.
