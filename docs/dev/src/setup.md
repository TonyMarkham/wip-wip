# Set Up The Distro

> [!PURPOSE]
>
> Let the client log in to a distro over SSH. Do this once for each distro you
> run the server in.

The client reaches the distro only over SSH, at `127.0.0.1` on Windows. WSL
forwards ports the distro listens on to `127.0.0.1` on Windows: its
`localhostForwarding` setting does this, and is on by default. So the client
needs:

- sshd in the distro, listening on `127.0.0.1` on a port of its own;
- an SSH key on Windows with no passphrase, because the client cannot ask for
  one;
- that key's public half in the distro user's `authorized_keys`;
- the distro's host key in your `known_hosts`, because the client refuses a
  host it doesn't know;
- `wip-wip.toml` at the repo root, which tells the client the user, key and
  port.

You work in two windows on this page:

- **Windows** blocks run in PowerShell, at the repo root. Use the same window
  for the whole page: steps 2 and 10 store values in it that later steps use.
- **Linux** blocks run in the distro's window, which step 3 opens.

The steps are written for Ubuntu. [Undo The Setup](undo-setup.md) reverses
them.

### 1. List the distros

```powershell shell-windows
wsl -l -v
```

> [!WARNING]
>
> If `wsl` is not recognized, or it lists no distros, install one as in
> [Install a distro](#install-a-distro) below, then run this step again.

> [!NOTE]
>
> It lists your installed distros, so yours will differ. `*` marks the default
> one, and `STATE` only says whether it is running now. Pick the distro you
> will use: step 2 needs its `NAME` exactly as listed. It must have `2` under
> `VERSION`; if it has `1`, step 2 converts it.

```text expected-result
  NAME            STATE           VERSION
* Ubuntu-26.04    Running         2
  Ubuntu-24.04    Stopped         2
```

#### Install a distro

Only if step 1 lists no distro. Skip it if you already have one to use.

List the distros WSL can install:

```powershell shell-windows
wsl --list --online
```

> [!NOTE]
>
> Only the start of the list is shown here. It changes as new releases come
> out. The install command takes a `NAME` from it. The rest of this page is
> written for Ubuntu, so pick an Ubuntu release.

```text expected-result
The following is a list of valid distributions that can be installed.
Install using 'wsl.exe --install <Distro>'.

NAME                            FRIENDLY NAME
Ubuntu                          Ubuntu
Ubuntu-26.04                    Ubuntu 26.04 LTS
Ubuntu-24.04                    Ubuntu 24.04 LTS
```

Then install it.

> [!IMPORTANT]
>
> Replace `Ubuntu-26.04` with the `NAME` you picked, exactly as listed.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run it in a PowerShell window opened with **Run as administrator**. If it
> > asks you to restart Windows, do, and run it again afterwards.
>
> ```powershell shell-windows
> $Distro = 'Ubuntu-26.04'
> wsl --install -d $Distro
> ```
>
> > [!EXPECTED]
> >
> > The distro starts and asks for a new user name and password. That user is
> > the distro's default user, and its password is the one `sudo` asks for on
> > this page. Close that window and the administrator window, then run step 1
> > again in your own PowerShell window: it lists the new distro.

### 2. Choose the distro

> [!WHY]
>
> Every later Windows command names the distro through `$Distro`, so its name
> is typed once, here, and checked straight away. `$Distro` lasts as long as
> this PowerShell window.

> [!IMPORTANT]
>
> Replace `Ubuntu-26.04` with the `NAME` of your distro from step 1, exactly
> as listed.

```powershell shell-windows
$Distro = 'Ubuntu-26.04'
wsl -d $Distro -e true
```

> [!WARNING]
>
> If it prints `There is no distribution with the supplied name.`, the name
> doesn't match the list in step 1: set `$Distro` again.

```text expected-result
```

#### Convert the distro to WSL2

Only if step 1 showed `1` under `VERSION` for your distro. Only WSL2 forwards
the distro's ports to Windows.

```powershell shell-windows
wsl --set-version $Distro 2
```

> [!EXPECTED]
>
> `wsl -l -v` shows `2` under `VERSION` for your distro.

### 3. Open a window in the distro

> [!WHY]
>
> The Linux steps need a shell in the distro. Opening it from this PowerShell
> window uses `$Distro`, and leaves this window free for the Windows steps.

```powershell shell-windows
Start-Process wsl -ArgumentList '-d', $Distro
```

> [!EXPECTED]
>
> A new window opens with the distro's prompt, such as
> `tony@HOST:/mnt/d/git/wip-wip$`. Keep it open: every Linux block on this page
> runs in it.

### 4. Check that systemd is on

> [!WHY]
>
> sshd runs as a systemd service, and WSL starts systemd only if
> `/etc/wsl.conf` asks it to.

```bash shell-linux
ps -p 1 -o comm=
```

> [!WARNING]
>
> If it prints anything but `systemd`, turn systemd on below.

```text expected-result
systemd
```

#### Turn systemd on

> [!ELEVATED]
>
> > [!NOTE]
> >
> > `sudo` asks for your distro user's password.
>
> ```bash shell-linux
> sudoedit /etc/wsl.conf
> ```
>
> > [!EXPECTED]
> >
> > The file opens in nano, the editor `sudoedit` uses on Ubuntu.

Add these lines at the end of the file, then save and leave nano: Ctrl+O,
Enter, Ctrl+X.

```ini source path=/etc/wsl.conf mode=append
[boot]
systemd=true
```

WSL reads the file only when the distro starts, so stop WSL from PowerShell:

> [!CAUTION]
>
> This stops every running distro, and closes the distro's window from step 3.

```powershell shell-windows
wsl --shutdown
```

```text expected-result __unverified__
```

Open the distro's window again with step 3's command, and run the check again.

### 5. Install sshd

> [!WHY]
>
> The client logs in to the distro through sshd, which comes in the
> `openssh-server` package. Some Ubuntu images have it already.

#### Check

```bash shell-linux
dpkg -s openssh-server | grep '^Status'
```

> [!WARNING]
>
> If it prints nothing, or says the package is not installed, install it
> below.

```text expected-result
Status: install ok installed
```

#### Install

> [!ELEVATED]
>
> > [!NOTE]
> >
> > `sudo` may ask for your distro user's password.
>
> ```bash shell-linux
> sudo apt update
> sudo apt install -y openssh-server
> ```
>
> > [!EXPECTED]
> >
> > apt ends without an `E:` error line, and the check above prints
> > `Status: install ok installed`.

### 6. Give sshd its own port

> [!WHY]
>
> All WSL2 distros share one network, so two distros cannot both listen on
> port 22, and Windows may run its own sshd there too. A port of its own keeps
> this distro's sshd apart, and since the client always connects to
> `127.0.0.1`, the port is also what decides which distro it reaches. This book
> uses `2222`.

> [!NOTE]
>
> If another distro already uses `2222`, pick another free port and use it in
> place of `2222` on this page and in `wip-wip.toml`. Once this file is in
> place, sshd stops listening on port 22, so anything that logged in to this
> distro on port 22 must use the new port.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > `sudo` may ask for your distro user's password.
>
> ```bash shell-linux
> sudoedit /etc/ssh/sshd_config.d/wip-wip.conf
> ```
>
> > [!EXPECTED]
> >
> > nano opens an empty file.

Write the file as below, then save and leave nano: Ctrl+O, Enter, Ctrl+X.

```text source path=/etc/ssh/sshd_config.d/wip-wip.conf
Port 2222
ListenAddress 127.0.0.1
PubkeyAuthentication yes
AllowStreamLocalForwarding yes
```

`ListenAddress 127.0.0.1` keeps sshd unreachable from outside the machine.
`AllowStreamLocalForwarding` lets the client reach the server's Unix socket
through the SSH connection; without it, every run ends in
`the server did not answer`. It is on by default, and the line makes sure no
other file turns it off. Ubuntu's `sshd_config` reads the files in
`sshd_config.d` first, and the first value sshd reads for a setting wins.

### 7. Apply the port

> [!WHY]
>
> On Ubuntu, sshd is started by `ssh.socket`, which takes its port and address
> from sshd's config only when systemd reloads. The distro's own
> `/usr/share/doc/openssh-server/README.Debian.gz` gives these steps for a
> file in `sshd_config.d`: reload systemd, then restart `ssh.socket`.

First check the new file for errors.

> [!WARNING]
>
> If `sshd -t` prints anything, the file has an error: fix it in step 6 before
> going on.

> [!ELEVATED]
>
> ```bash shell-linux
> sudo sshd -t
> ```
>
> ```text expected-result
> ```

Then apply it.

> [!ELEVATED]
>
> ```bash shell-linux
> sudo systemctl daemon-reload
> sudo systemctl restart ssh.socket
> ```
>
> ```text expected-result
> ```

Check that `ssh.socket` starts with the distro, which is Ubuntu's default:

```bash shell-linux
systemctl is-enabled ssh.socket
```

> [!WARNING]
>
> If it prints `disabled`, run `sudo systemctl enable ssh.socket`.

```text expected-result
enabled
```

Check that sshd listens on the new port:

```bash shell-linux
ss -tln | grep 2222
```

> [!WARNING]
>
> If it prints nothing, `ssh.socket` hasn't taken the port: check
> `systemctl status ssh.socket`, and that step 6's file is exactly as shown.

```text expected-result
LISTEN 0      4096        127.0.0.1:2222      0.0.0.0:*
```

### 8. Create the client's key

> [!WHY]
>
> The client logs in with this key only, and it cannot ask for a passphrase,
> so the key must have none. The first line makes sure your `.ssh` folder
> exists, since `ssh-keygen` does not create it.

> [!IMPORTANT]
>
> Press Enter at both passphrase prompts, leaving them empty. Don't pass the
> empty passphrase with `-N` instead: how PowerShell passes an empty argument
> differs between versions, and in PowerShell 7 `-N '""'` sets the passphrase
> to two quote characters.

> [!WARNING]
>
> If it says the key already exists and asks whether to overwrite it, answer
> `n` and keep the existing key, as long as it has no passphrase.

```powershell shell-windows
New-Item -ItemType Directory -Force "$env:USERPROFILE\.ssh" | Out-Null
ssh-keygen -t ed25519 -f "$env:USERPROFILE\.ssh\wip-wip" -C wip-wip
```

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\wip-wip
Your public key has been saved in C:\Users\tony\.ssh\wip-wip.pub
The key fingerprint is:
SHA256:0DOWK4kIqah/EDUoCE/4Rm/GgGXX4zUL891M7MwIpfU wip-wip
The key's randomart image is:
+--[ED25519 256]--+
|+++...   .o.     |
|==+.o =.++ .o    |
|o+.= o.*B= OE    |
|o.+.=..+o+o *    |
|o..+. o S        |
|. .    .         |
|.  .             |
| .  .            |
|  ..             |
+----[SHA256]-----+
```

Check that both halves exist:

```powershell shell-windows
Test-Path "$env:USERPROFILE\.ssh\wip-wip", "$env:USERPROFILE\.ssh\wip-wip.pub"
```

```text expected-result
True
True
```

### 9. Authorize the key in the distro

> [!WHY]
>
> sshd lets the client log in as the distro's user only if the key's public
> half is in that user's `authorized_keys`. The first line finds your Windows
> user folder from inside the distro, and `tr` drops any Windows line endings
> from the key.

> [!WARNING]
>
> If it says `No such file or directory` for `wip-wip.pub`, the key from step 8
> isn't there.

```bash shell-linux
profile="$(wslpath "$(cmd.exe /c 'echo %USERPROFILE%' 2>/dev/null | tr -d '\r')")"
mkdir -p ~/.ssh && chmod 700 ~/.ssh
tr -d '\r' < "$profile/.ssh/wip-wip.pub" >> ~/.ssh/authorized_keys
chmod 600 ~/.ssh/authorized_keys
```

```text expected-result
```

Check that the key is the last line of `authorized_keys`:

```bash shell-linux
tail -n 1 ~/.ssh/authorized_keys
```

```text expected-result
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHJJI8Gw5rWUbXAh5AwpxFALqOdGxSm8B4ilguKlb8ic wip-wip
```

### 10. Find the distro's user

> [!WHY]
>
> The client logs in as the distro's default user. Asking the distro for it,
> and keeping it in `$User`, saves typing it into the next two steps.

```powershell shell-windows
$User = wsl -d $Distro -e whoami
$User
```

> [!NOTE]
>
> The user is your own.

```text expected-result
tony
```

### 11. Trust the distro's host key

> [!WHY]
>
> The client connects only to an sshd whose host key is in
> `%USERPROFILE%\.ssh\known_hosts`, and it never adds one itself. Logging in
> once with `ssh` records it. `IdentitiesOnly=yes` makes `ssh` use only the
> key from step 8, so logging in also proves the client's key works.

> [!NOTE]
>
> When `ssh` asks whether to continue connecting, answer `yes`.

```powershell shell-windows
ssh -i "$env:USERPROFILE\.ssh\wip-wip" -o IdentitiesOnly=yes -p 2222 "$User@127.0.0.1" true
```

> [!WARNING]
>
> If it asks for a password or a passphrase, step 8 or 9 didn't work: the key
> has a passphrase, or isn't in `authorized_keys`. If it says
> `Connection refused`, sshd isn't listening on `2222`: go back to step 7.

```text expected-result
The authenticity of host '[127.0.0.1]:2222 ([127.0.0.1]:2222)' can't be established.
ED25519 key fingerprint is SHA256:w2xQzmyY4GYCpEKUTp7gKPsStSQsXACR99mcrzD5+ts.
This host key is known by the following other names/addresses:
    C:\Users\tony/.ssh/known_hosts:19: localhost
Are you sure you want to continue connecting (yes/no/[fingerprint])? yes
Warning: Permanently added '[127.0.0.1]:2222' (ED25519) to the list of known hosts.
```

### 12. Write `wip-wip.toml`

> [!WHY]
>
> The client reads `wip-wip.toml` from the directory it runs in, which is why
> it runs from the repo root. If your clone already has one, it holds the user
> and key of whoever wrote it, not yours.

Print your own `user` and `key` lines:

```powershell shell-windows
"user = `"$User`""
"key  = '$env:USERPROFILE\.ssh\wip-wip'"
```

> [!NOTE]
>
> Both lines are your own.

```text expected-result
user = "tony"
key  = 'C:\Users\tony\.ssh\wip-wip'
```

Create `wip-wip.toml` at the repo root, or open it if it is already there, in
any editor. Make it match the file below, with those two lines in place of its
`user` and `key`:

```toml source path=wip-wip.toml
[wsl]
# The distro's default user, from step 10.
user = "tony"
# The full path of the private key from step 8.
key  = 'C:\Users\tony\.ssh\wip-wip'
# The port sshd listens on, from step 6. It decides which distro the client
# reaches.
port = 2222

[server]
# Where the Build page puts the server. Leave it as it is.
binary = 'target\x86_64-unknown-linux-musl\release\wip-wip-server'
```

> [!NEXT]
>
> [Build](build.md)
