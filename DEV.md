# Developer notes

## Dependencies

Every version and feature is declared once, in `[workspace.dependencies]`
in the root `Cargo.toml`. Member crates use `{ workspace = true }`.

### Rust crates

| Crate | Version | Features | Licence | Used by | Purpose |
|---|---|---|---|---|---|
| `axum` | 0.8.9 | default | MIT | server, axum-interprocess | HTTP routes (`GET /health`, `POST /get-branches`, `POST /fetch`) and the `Listener` trait |
| `axum-extra` | 0.12.6 | `protobuf` | MIT | server | `Protobuf<T>` request/response type |
| `bytes` | 1.12.2 | — | MIT | client, axum-interprocess | request and response bodies |
| `http-body-util` | 0.1.5 | — | MIT | client, axum-interprocess, server (tests) | `Full` request bodies, collecting response bodies |
| `hyper` | 1.13.0 | `client`, `http1` | MIT | client, axum-interprocess | client side of HTTP over the pipe/socket |
| `hyper-util` | 0.1.21 | `tokio` | MIT | axum-interprocess | `TokioIo` adapter between tokio IO and hyper |
| `tokio` | 1.54.1 | `macros`, `rt-multi-thread`, `time` | MIT | server, client, axum-interprocess | async runtime |
| `interprocess` | 2.4.11 | `tokio` | 0BSD OR Apache-2.0 | common, client, axum-interprocess | named pipe (Windows) / Unix domain socket (Linux, macOS) |
| `git2` | 0.21.0 | `https`, `ssh` | MIT OR Apache-2.0 | git-ops | lists a remote's branches and fetches, over SSH, HTTPS or a local path |
| `prost` | 0.14.6 | default | Apache-2.0 | proto, client, server (tests) | protobuf encode/decode |
| `prost-build` | 0.14.6 | — | Apache-2.0 | proto (build-dependency) | generates Rust types from the `.proto` |
| `protox` | 0.10.0 | — | MIT OR Apache-2.0 | proto (build-dependency) | pure-Rust protobuf compiler, so no `protoc` install is needed |
| `tracing` | 0.1.44 | — | MIT | server, client, axum-interprocess, git-ops | logging facade |
| `tracing-subscriber` | 0.3.23 | `env-filter` | MIT | server, client (binaries only) | log output to stderr, filtered by `RUST_LOG` |
| `thiserror` | 2.0.21 | — | MIT OR Apache-2.0 | every crate but proto | per-crate error enums |
| `error-location` | 0.1.0 | — | MIT | every crate | `ErrorLocation` carried by every error variant |
| `clap` | 4.6.10 | `derive` | MIT OR Apache-2.0 | client | `client health`, `client git <url>`, `client fetch <repo>` |
| `rpassword` | 7.5.5 | — | Apache-2.0 | client | reads a password or token from the terminal without echoing it |
| `libc` | 0.2.191 | — | MIT OR Apache-2.0 | common (Unix) | `setsid` for detaching the server |
| `tempfile` | 3.27.0 | — | MIT OR Apache-2.0 | git-ops (tests) | temporary repositories for the fetch tests |
| `widestring` | 1.2.1 | — | MIT OR Apache-2.0 | common (Windows) | UTF-16 SDDL string for the pipe's security descriptor |

Declarations removed because nothing used them (cargo warned about
each): `axum` and `clap` from `common`, `clap` and `interprocess` from
`server`, `axum` from `client`.

Notes:

- `git2` 0.21 has no default features (it used to default to
  `ssh` + `https`). Both are enabled explicitly: `features = ["https", "ssh"]`.
- `axum-extra` 0.12.6 depends on `axum` 0.8.9 and `prost` 0.14, which
  match the versions above.

### Native C libraries built into the binaries

`git2`, a dependency of `git-ops` only, compiles C code into the server
binary, which links `git-ops`. Crate metadata only shows
the Rust crates' licences, so these are tracked by hand.

| Library | Comes from | Licence | Platforms |
|---|---|---|---|
| libgit2 1.9.x | `libgit2-sys` 0.18.8 | GPLv2 **with linking exception** | all |
| zlib | bundled with libgit2 / `libz-sys` | Zlib | all |
| PCRE2 + sljit | bundled with libgit2 | BSD-style | all |
| winhttp definition files | bundled with libgit2 | LGPL | Windows only |
| libssh2 | `libssh2-sys` 0.3.4 | BSD-3-Clause | all |
| OpenSSL | `openssl-sys` 0.9.x (libssh2's crypto backend on Linux and macOS, libgit2's HTTPS backend on Linux) | Apache-2.0 (OpenSSL 3) | Linux, macOS only. Windows uses WinCNG for SSH and WinHTTP for HTTPS; macOS uses SecureTransport for HTTPS |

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
- Rust crates, each listed by name in `deny.toml`:
  - Unicode-3.0: `unicode-ident` (every derive macro, build-time only)
    and the ICU4X crates (`icu_*`, `zerovec`, `yoke`, `litemap`,
    `tinystr`, `writeable`, …) that git2 pulls in through `url` and `idna`
  - BSD-3-Clause: `matchit`, axum's router
  - 0BSD: `recvmsg` and `doctest-file`, interprocess's dependencies
  - Zlib: `foldhash`, through prost-build (build-time only)

A new crate under any other licence fails `just deny` until it is
approved and added to `deny.toml`.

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

Files:

| File | What it is |
|---|---|
| `deny.toml` | allows MIT and Apache-2.0, plus each approved exception by crate name, with its reason |
| `about.toml` | cargo-about's accepted licences and target platforms; skips build and dev dependencies, which aren't shipped |
| `about.hbs` | Markdown template for the Rust crate part of the notices |
| `licenses/libgit2.md`, `licenses/libssh2.md` | the C libraries' `COPYING` texts, taken from `libgit2-sys` 0.18.8 and `libssh2-sys` 0.3.4. cargo-about can't see bundled C code, so these are kept by hand. Update them when those crates are upgraded |
| `THIRD-PARTY-NOTICES.md` | generated, never edited by hand, shipped with every binary |

Commands:

```powershell
just deny
```

```powershell
just notices
```

Run `just notices` after any dependency change, and commit the result.

## Build prerequisites

- Stable Rust toolchain, edition 2024.
- A C compiler, for libgit2 and libssh2: MSVC Build Tools on Windows,
  `cc`/`clang` on Linux and macOS.
- Linux and macOS: OpenSSL development files and `pkg-config`, for
  libssh2 and, on Linux, libgit2's HTTPS. Without them the build stops in
  `openssl-sys` with "Could not find directory of OpenSSL installation".
  - Debian, Ubuntu, WSL: `sudo apt install libssl-dev pkg-config`
  - Fedora: `sudo dnf install openssl-devel pkgconf-pkg-config`
  - macOS: `brew install openssl@3 pkg-config`
- No `protoc` install is needed: `protox` compiles the `.proto` files.

`just check-cross` can't check `git-ops` or the server from Windows: git2's build
scripts compile C code (zlib, OpenSSL, libgit2) for the target, which
needs that platform's C toolchain. Every other crate cross-checks.

## How `get-branches` reaches a repository

The form of the URL picks the transport:

| URL | Transport | Signs in with |
|---|---|---|
| `git@github.com:owner/repo.git` | SSH | your SSH agent's key |
| `ssh://git@github.com/owner/repo.git` | SSH | your SSH agent's key |
| `https://github.com/owner/repo.git` | HTTPS | nothing for a public repo, git's credential helper for a private one |
| `/srv/repo.git`, `C:/repos/repo`, `../repo`, `file:///srv/repo.git` | local | nothing |

`http://` URLs and HTTPS URLs that carry a password are refused. A login
sent for an SSH or local URL is refused too.

`client fetch <repo> [--remote <name>]` fetches a remote (`origin` when
none is named) into the repository at `<repo>`, from the URL the
repository's config gives that remote, so the table above applies to
that URL. A relative local URL is resolved against the server's working
folder, not the repository's. The client prints `already up to date`, or
each ref that changed as `old new name`, with `(none)` for the side that
has no object. It shows no progress while the fetch runs.

When the remote wants credentials the server can't supply, the server
doesn't fail: it answers `CredentialsNeeded` with the reason, and the
client acts on it:

| Reason | What the client does |
|---|---|
| HTTPS, no saved login | asks you for a user name and a password or token (for GitHub, a personal access token), typed without echo, and sends the request again |
| HTTPS, login refused | asks again, up to 3 logins in all |
| SSH, no agent, empty agent, keys refused | prints what to fix (see *Troubleshooting SSH*). A login can't help: SSH only signs in with the agent |

A login typed at the prompt is sent for that request only. It isn't saved
and the server neither logs nor keeps it; the next run asks again unless
a credential helper has a login saved (see *HTTPS setup*).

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

The server copies its environment once, when it starts. If it was
started before the agent was running, stop it (`pkill wip-wip-server`)
and the next request starts a fresh one that can see the agent.

### SSH on WSL

WSL is a separate Linux machine as far as SSH is concerned. It has its
own `~/.ssh`, and it can't see the Windows agent or the Windows
`known_hosts`. Everything below runs inside WSL, even on a PC that is
already set up on the Windows side.

**1. Make a key for WSL.** Press Enter to accept the default path, and
set a passphrase:

```bash
ssh-keygen -t ed25519 -C "$(whoami)@$(hostname) (WSL)"
```

**2. Register the public key on GitHub** as an Authentication Key, with
the GitHub CLI. `gh` needs the `admin:public_key` permission, which a
plain `gh auth login` doesn't grant; without it `gh ssh-key add` fails
with "HTTP 404". Each command below prints a one-time code: open
https://github.com/login/device in a Windows browser and enter it.

Check whether `gh` is installed and signed in inside WSL:

```bash
gh auth status
```

If `gh` isn't installed:

```bash
sudo apt install gh
```

If it isn't signed in, sign in with the permission:

```bash
gh auth login -h github.com -s admin:public_key
```

If it is already signed in, add the permission:

```bash
gh auth refresh -h github.com -s admin:public_key
```

Then add the key:

```bash
gh ssh-key add ~/.ssh/id_ed25519.pub --type authentication --title "$(hostname) WSL"
```

Or print it and paste it into GitHub under
**Settings → SSH and GPG keys → New SSH key**:

```bash
cat ~/.ssh/id_ed25519.pub
```

**3. Run an agent that survives new shells.** `keychain` starts one
agent and reuses it in every later shell:

```bash
sudo apt install keychain
```

```bash
echo 'eval "$(keychain --eval --quiet id_ed25519)"' >> ~/.bashrc
```

```bash
source ~/.bashrc
```

The first shell asks for the key's passphrase once. Check the key is
loaded:

```bash
ssh-add -l
```

**4. Trust GitHub's host key.** Compare the fingerprint it shows with
the ones on GitHub's "GitHub's SSH key fingerprints" docs page before
answering `yes`. It should end with "Hi <user>! You've successfully
authenticated":

```bash
ssh -T git@github.com
```

Without this the server answers 502 with "invalid or unknown remote ssh
hostkey". Check the entry is there:

```bash
ssh-keygen -F github.com
```

**5. Restart the server from a shell that can see the agent:**

```bash
pkill wip-wip-server
```

```bash
./target/release/client git git@github.com:TonyMarkham/wip-wip.git
```

### Troubleshooting SSH

`ssh -T git@github.com` working does **not** mean the server can sign
in. `ssh` reads `~/.ssh/id_ed25519` from disk; the server never reads
key files and only asks the agent named in its own `SSH_AUTH_SOCK`.

**"invalid or unknown remote ssh hostkey"**: `github.com` isn't in
`~/.ssh/known_hosts`. Check, then add it (step 4):

```bash
ssh-keygen -F github.com
```

```bash
ssh -T git@github.com
```

The server reads `known_hosts` on every request, so no restart is
needed.

The client says what is wrong with the agent. Each message and its fix:

**"no SSH agent answered at …"**: no agent is running. Start one and
load the key (step 3 makes this permanent):

```bash
eval "$(ssh-agent -s)" && ssh-add ~/.ssh/id_ed25519
```

Then stop the server, so the next request starts one that sees the
agent:

```bash
pkill wip-wip-server
```

**"the server found no SSH agent at …, but this shell's agent is at
…"**: the server was started before the agent, and copied the
environment it had then. Stop it and run the request again:

```bash
pkill wip-wip-server
```

```bash
./target/release/client git git@github.com:TonyMarkham/wip-wip.git
```

**"the SSH agent at … holds no keys"**: load the key:

```bash
ssh-add ~/.ssh/id_ed25519
```

**"… refused every key in the SSH agent at …"**: the agent's keys
aren't registered on GitHub. Compare the fingerprints:

```bash
ssh-add -l
```

```bash
gh ssh-key list
```

and register the missing one (step 2).

## HTTPS setup for `get-branches`

A public repository needs no setup. For a private one, libgit2 asks after
the remote answers 401, and the server takes the credentials from git's
credential helper, the same one `git fetch` uses (`credential.helper` in
the system, global or XDG git config).

- **Windows:** Git for Windows sets `credential.helper = manager` (Git
  Credential Manager), which keeps the login in Windows Credential Manager
  as `git:https://github.com`. `gh auth logout` doesn't remove it;
  `git credential-manager github logout <user>` does.
- **Linux / macOS:** configure a helper, for example Git Credential
  Manager, `osxkeychain`, or `gh auth setup-git`.

The TLS certificate is checked against the system's trusted roots.

### HTTPS on WSL

WSL can use the Windows Git Credential Manager, so it shares the
Windows login and needs no second one:

```bash
git config --global credential.helper "/mnt/c/Program\ Files/Git/mingw64/bin/git-credential-manager.exe"
```

Check it reaches the saved login. This lists the branches without asking
for a password:

```bash
git ls-remote --heads https://github.com/TonyMarkham/wip-wip.git
```

Then through the server:

```bash
./target/release/client git https://github.com/TonyMarkham/wip-wip.git
```

The server reads the git config on every request, so it needs no restart
after the helper is set.

### When no login is saved

The client starts the server with `GCM_INTERACTIVE=never` and
`GIT_TERMINAL_PROMPT=0` (and adds `GCM_INTERACTIVE` to `WSLENV`, so the
Windows GCM used from WSL sees it too). A helper with no saved login
then answers "nothing" at once instead of opening a sign-in window
nobody would see, the server answers `CredentialsNeeded`, and the client
asks you on the terminal. For GitHub, give your user name and a personal
access token: GitHub refuses account passwords over HTTPS.

That login isn't saved. To stop being asked, save a login in the helper
by running any `git` command against the remote once, in a terminal:

```bash
git ls-remote --heads https://github.com/TonyMarkham/wip-wip.git
```

A server started by an older client lacks these variables, and its
helper may still open a window. Stop it once after upgrading:

```bash
pkill wip-wip-server
```

```powershell
Stop-Process -Name wip-wip-server
```
