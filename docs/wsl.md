# WSL setup

One-time setup inside the distro for `wip-wip wsl <distro>`. The examples
use the distro `Ubuntu`, port `2222` and the key from
[windows.md](windows.md).

Every WSL2 distro shares one network stack, so each distro's sshd needs its
own port. sshd listens on 127.0.0.1 only, and WSL forwards that port to
127.0.0.1 on Windows. Nothing is reachable from outside the machine.

## 1. systemd

sshd runs as a systemd service. Check that systemd is on:

```sh
ps -p 1 -o comm=
```

If that prints anything but `systemd`, add this to `/etc/wsl.conf`, then run
`wsl --shutdown` in Windows and open the distro again:

```ini
[boot]
systemd=true
```

## 2. sshd

```sh
sudo apt update
sudo apt install -y openssh-server
```

Create `/etc/ssh/sshd_config.d/wip-wip.conf`:

```text
Port 2222
ListenAddress 127.0.0.1
PubkeyAuthentication yes
AllowStreamLocalForwarding yes
```

`AllowStreamLocalForwarding` is what lets the client reach the server's Unix
socket through the SSH connection. It is on by default; the line makes sure
no other file turns it off. sshd uses the first value it reads for each
setting, and Ubuntu reads `sshd_config.d` before the rest of `sshd_config`.

Check the config and apply it:

```sh
sudo sshd -t
sudo systemctl daemon-reload
sudo systemctl enable --now ssh
sudo systemctl restart ssh.socket ssh 2>/dev/null || sudo systemctl restart ssh
```

On recent Ubuntu, sshd is started by `ssh.socket`, which takes its port from
`sshd_config` at `daemon-reload`. That is why the reload comes before the
restart.

Check it is listening:

```sh
ss -tln | grep 2222
```

## 3. Authorized key

Run this in Windows PowerShell. It appends the public key from
[windows.md](windows.md) to the distro's default user:

```powershell
Get-Content "$env:USERPROFILE\.ssh\wip-wip.pub" | wsl -d Ubuntu -- sh -c 'mkdir -p ~/.ssh && chmod 700 ~/.ssh && cat >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys'
```

Then go back to step 4 of [windows.md](windows.md) to trust the host key.

## Where the server lives

The client installs everything in `~/.local/share/wip-wip/` (mode 0700):

| File             | What it is                                 |
|------------------|--------------------------------------------|
| `wip-wip-server` | the server binary, uploaded by the client  |
| `server.sock`    | the Unix socket the server listens on      |
| `server.pid`     | the running server's pid                   |
| `server.log`     | the server's log, appended on every start  |

To stop the server by hand:

```sh
kill "$(cat ~/.local/share/wip-wip/server.pid)"
```

## If the client cannot connect

- `connecting to ... failed`: the distro or sshd is not running. Open the
  distro with `wsl -d Ubuntu` and check `systemctl status ssh`. WSL may stop
  an idle distro, which stops sshd and the server with it.
- `host key ... is not trusted`: do step 4 of [windows.md](windows.md). If
  the distro was reinstalled, remove the old `[127.0.0.1]:2222` line from
  `%USERPROFILE%\.ssh\known_hosts` first.
- `rejected the key`: redo step 3, and check `user` in `wip-wip.toml`
  matches `wsl -d Ubuntu whoami`.
- `the server did not answer`: read `~/.local/share/wip-wip/server.log`.
