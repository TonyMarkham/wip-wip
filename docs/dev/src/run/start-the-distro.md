# Start The Distro

> [!PURPOSE]
>
> Have the distro running, with sshd listening, before the client connects.

> [!WHY]
>
> The client doesn't start the distro: it only connects to its sshd on
> `127.0.0.1`. WSL shuts down an idle distro, after 15 seconds by default
> (`instanceIdleTimeout` in `.wslconfig`), and that stops sshd and the server
> with it. A window open in the distro keeps it running.

Windows blocks run in PowerShell, at the repo root. Use the same window for
the run pages after this one: step 1 stores the distro's name in it, and they
use that. Linux blocks run in the distro's window from step 2.

### 1. Choose the distro

> [!WHY]
>
> The commands on the run pages name the distro through `$Distro`, which lasts
> only as long as its PowerShell window. Set it in each new window.

> [!IMPORTANT]
>
> Replace `Ubuntu-26.04` with your distro's `NAME`, exactly as `wsl -l -v`
> lists it.

```powershell shell-windows
$Distro = 'Ubuntu-26.04'
wsl -d $Distro -e true
```

> [!WARNING]
>
> If it prints `There is no distribution with the supplied name.`, the name
> doesn't match `wsl -l -v`: set `$Distro` again.

```text expected-result
```

### 2. Open a window in the distro

> [!NOTE]
>
> If the distro's window from [Set Up The Distro](../setup.md) is still open,
> skip this step.

```powershell shell-windows
Start-Process wsl -ArgumentList '-d', $Distro
```

> [!EXPECTED]
>
> A new window opens with the distro's prompt. Leave it open, and go back to
> PowerShell.

### 3. Check that this distro is set up

> [!WHY]
>
> sshd listens on `2222` only in a distro that
> [Set Up The Distro](../setup.md) has been through. Its port file shows
> whether it has.

```bash shell-linux
cat /etc/ssh/sshd_config.d/wip-wip.conf
```

> [!WARNING]
>
> If it says `No such file or directory`, this distro hasn't been set up: go
> through [Set Up The Distro](../setup.md) first, from step 1. Check that
> `$Distro` names the distro you set up, too.

```text expected-result
Port 2222
ListenAddress 127.0.0.1
PubkeyAuthentication yes
AllowStreamLocalForwarding yes
```

### 4. Check that sshd is listening

> [!WHY]
>
> `ssh.socket` starts listening when the distro starts, so this shows the
> client has something to connect to.

```bash shell-linux
ss -tln | grep 2222
```

> [!WARNING]
>
> If it prints nothing even though step 3 shows the port file, sshd hasn't
> taken the port: go through [Apply the port](../setup.md#7-apply-the-port)
> again.

```text expected-result
LISTEN 0      4096        127.0.0.1:2222      0.0.0.0:*
```

> [!NEXT]
>
> [Run The Client](run-the-client.md)
