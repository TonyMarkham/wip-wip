# Undo The Setup

> [!PURPOSE]
>
> Remove what [Set Up The Distro](setup.md) and the client put in a distro and
> on Windows, and give the distro's sshd back port 22.

> [!SETUP]
>
> [Start The Distro](run/start-the-distro.md), steps 1 and 2 only, for the
> distro to undo.

Its later steps check that the distro is fully set up, so skip them: this page
also undoes a setup that stopped partway.

Windows blocks run in PowerShell, in the window where Start The Distro set
`$Distro`. Linux blocks run in the distro's window.

This leaves sshd installed and systemd on, since other things in the distro
may use them, and leaves `wip-wip.toml` as it is.

### 1. Stop the server

```bash shell-linux
kill "$(cat ~/.local/share/wip-wip/server.pid)"
```

> [!WARNING]
>
> If it says `server.pid` doesn't exist, no server is running: go on to step 2.

```text expected-result __unverified__
```

### 2. Remove the server's files

```bash shell-linux
rm -rf ~/.local/share/wip-wip
```

```text expected-result __unverified__
```

### 3. Remove the client's key from the distro

> [!WHY]
>
> [Authorize the key in the distro](setup.md#9-authorize-the-key-in-the-distro)
> added the key as a line ending in `wip-wip`, its comment from
> [Create the client's key](setup.md#8-create-the-clients-key). This deletes
> that line, and leaves any other keys.

```bash shell-linux
sed -i '/ wip-wip$/d' ~/.ssh/authorized_keys
grep -c ' wip-wip$' ~/.ssh/authorized_keys
```

```text expected-result __unverified__
0
```

### 4. Give sshd back port 22

> [!WHY]
>
> Removing the port file from
> [Give sshd its own port](setup.md#6-give-sshd-its-own-port) puts sshd's
> default back. As when it was added, `ssh.socket` takes the change only after
> systemd reloads.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > `sudo` may ask for your distro user's password.
>
> ```bash shell-linux
> sudo rm /etc/ssh/sshd_config.d/wip-wip.conf
> sudo systemctl daemon-reload
> sudo systemctl restart ssh.socket
> ```
>
> ```text expected-result __unverified__
> ```

Check that sshd listens on port 22 again:

```bash shell-linux
ss -tln | grep ':22 '
```

> [!NOTE]
>
> This is sshd's default on Ubuntu: port 22 on every address.

```text expected-result __unverified__
LISTEN 0      4096          0.0.0.0:22        0.0.0.0:*
LISTEN 0      4096             [::]:22           [::]:*
```

### 5. Forget the distro's host key

> [!WHY]
>
> [Trust the distro's host key](setup.md#11-trust-the-distros-host-key)
> recorded it in your `known_hosts` under `[127.0.0.1]:2222`.

```powershell shell-windows
ssh-keygen -R "[127.0.0.1]:2222"
```

> [!EXPECTED]
>
> It says it updated `known_hosts`, and kept the old file as
> `known_hosts.old`.

### 6. Delete the client's key

> [!CAUTION]
>
> Every distro you set up uses this one key. Delete it only once you have
> undone the setup in all of them.

```powershell shell-windows
Remove-Item "$env:USERPROFILE\.ssh\wip-wip", "$env:USERPROFILE\.ssh\wip-wip.pub"
```

```text expected-result __unverified__
```
