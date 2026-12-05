# When A Run Fails

> [!PURPOSE]
>
> Find what a failed run's error means, and what fixes it.

The client stops at the first thing that goes wrong and prints one line saying
what. With `cargo run`, that line comes just before cargo's own
`error: process didn't exit successfully` line. It ends with where in the code
the error was raised, in square brackets. For example, running the client
outside the repo root prints:

> [!NOTE]
>
> The paths and the distro's name are those of the machine this was captured
> on.

```text expected-result
     Running `D:\git\wip-wip\target\debug\wip-wip.exe wsl Ubuntu-26.04`
reading wip-wip.toml failed: The system cannot find the file specified. (os error 2) [crates\wip-wip\src\config.rs:26:26]

error: process didn't exit successfully: `D:\git\wip-wip\target\debug\wip-wip.exe wsl Ubuntu-26.04` (exit code: 1)
```

Find the start of the client's line below. The errors are grouped by how far
the run got.

## Before it connects

`error: the following required arguments were not provided: <DISTRO>`
: `$Distro` isn't set in this PowerShell window, so `wsl $Distro` passed no
  name. Set it, as in [Choose the distro](start-the-distro.md#1-choose-the-distro).

`reading wip-wip.toml failed`
: The client didn't find `wip-wip.toml` where it ran. Run it from the repo
  root, where [Write `wip-wip.toml`](../setup.md#12-write-wip-wiptoml) put it.

`parsing wip-wip.toml failed`
: `wip-wip.toml` isn't valid, or has a key the client doesn't know. Compare it
  with the file in [Write `wip-wip.toml`](../setup.md#12-write-wip-wiptoml).

## Connecting and logging in

`loading ssh key ... failed`
: `key` in `wip-wip.toml` points at no key, or the key has a passphrase.
  Check [Create the client's key](../setup.md#8-create-the-clients-key).

`connecting to ... failed`
: The distro isn't running, or its sshd isn't listening on the port in
  `wip-wip.toml`. Go through [Start The Distro](start-the-distro.md).

`host key of ... is not trusted`
: The distro's host key isn't in `%USERPROFILE%\.ssh\known_hosts`. Do
  [Trust the distro's host key](../setup.md#11-trust-the-distros-host-key);
  the `ssh` command this error suggests doesn't work. If the distro was
  reinstalled, it has a new host key: first remove the old one with
  `ssh-keygen -R "[127.0.0.1]:2222"`.

`<user>@127.0.0.1:2222 rejected the key`
: The key isn't in the distro user's `authorized_keys`, or `user` in
  `wip-wip.toml` is the wrong user. Check
  [Authorize the key in the distro](../setup.md#9-authorize-the-key-in-the-distro)
  and [Find the distro's user](../setup.md#10-find-the-distros-user).

`negotiating the key hash with ... failed` or `logging in to ... failed`
: The SSH connection broke while logging in. Check that the distro is still
  running, and run again.

## Working in the distro

`reading ... failed; build it as described in DEV-win.md`
: The server isn't built. Do
  [Build the server](../build.md#2-build-the-server).

`uploading ... failed`
: Copying the server into the distro failed. The text after `failed:` says
  why, such as a full disk, or the distro stopping during the run.

`the running server reports pid ... but ... holds ...; not stopping it`
: A server is running whose pid differs from the one in `server.pid`, so the
  client won't stop it in case it is someone else's process. In the distro's
  window, stop it with `kill <pid>`, using the first pid in the error, and
  run again.

`pid file ... holds ..., not a pid`
: `server.pid` is damaged. In the distro's window, remove it with
  `rm ~/.local/share/wip-wip/server.pid`, and run again.

`stopping the old server (pid ...) failed`
: The old server didn't exit after being asked to. In the distro's window,
  stop it with `kill -9 <pid>`, using the pid in the error, and run again.

`` `...` on ... exited with status ... ``, or any other line about running a command, opening a session or a socket on the distro
: A command the client ran in the distro failed. The text after the last
  colon is that command's own error.

## Starting the server

`the uploaded server reports version ..., expected ...`
: The server was built from another commit than the client. Rebuild it, as in
  [Run A Changed Server](run-a-changed-server.md), and run again.

`the server did not answer after ... attempts`
: The server didn't answer its health check. Its log says whether it started:
  read it in the distro's window with
  `cat ~/.local/share/wip-wip/server.log`. If the log shows it listening,
  check that `AllowStreamLocalForwarding yes` is in the port file from
  [Give sshd its own port](../setup.md#6-give-sshd-its-own-port): without it,
  the client can't reach the server's socket. The debug log below shows the
  reason for each failed check.

## See more with the debug log

The client logs only warnings unless `RUST_LOG` asks for more. With it set to
`debug`, it also logs why each health check failed, or that it timed out.

```powershell shell-windows
$env:RUST_LOG = 'debug'
cargo run -p wip-wip -- wsl $Distro
Remove-Item Env:RUST_LOG
```

> [!EXPECTED]
>
> Lines marked `DEBUG` before the client's own line, such as
> `no healthy server` with the error that caused it, or
> `health check timed out`.
