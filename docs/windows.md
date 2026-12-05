# Windows setup

One-time setup on the Windows side for `wip-wip wsl <distro>`. Do
[wsl.md](wsl.md) as well, then come back to the last two sections here.

## 1. Build tools

Install the tools listed in [DEV-win.md](../DEV-win.md). They cover both
programs, including building the server as a Linux program.

## 2. SSH key

The client logs in with this key only. It must have no passphrase, because
the client cannot prompt for one.

```powershell
ssh-keygen -t ed25519 -f "$env:USERPROFILE\.ssh\wip-wip" -N '""'
```

The public half, `wip-wip.pub`, goes into the distro in [wsl.md](wsl.md).

## 3. Config

`wip-wip.toml` at the repo root. The client reads it from the directory it
runs in, so run it from the repo root.

```toml
[wsl]
user = "tony"                          # the distro's default user: wsl -d <distro> whoami
key  = 'C:\Users\tony\.ssh\wip-wip'    # the private key from step 2
port = 2222                            # the distro's sshd port, from wsl.md

[server]
binary = 'target\x86_64-unknown-linux-musl\release\wip-wip-server'
```

## 4. Trust the distro's host key

The client only connects to an sshd whose host key is in
`%USERPROFILE%\.ssh\known_hosts`. Record it once, after [wsl.md](wsl.md) is
done, and answer `yes`:

```powershell
ssh -i "$env:USERPROFILE\.ssh\wip-wip" -p 2222 tony@127.0.0.1 true
```

## 5. Build and run

Build the server and the client from the same commit: the client replaces
any server whose version (package version plus git short hash) differs from
its own.

```powershell
cargo build --release --target x86_64-unknown-linux-musl -p wip-wip-server
cargo run -p wip-wip -- wsl Ubuntu
```

Expected output:

```text
Ubuntu: wip-wip-server ok, version 0.1.0+a1b2c3d, pid 4321
```

The first run uploads and starts the server. Later runs reuse it while it is
healthy and the same version. Set `RUST_LOG=debug` to see why a run replaced
it.
