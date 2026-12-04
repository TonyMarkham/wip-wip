# 00. Before You Start

> [!PURPOSE]
>
> Every test needs:
>
> - PowerShell 7;
> - Git for Windows, with Git Credential Manager;
> - the OpenSSH Client, with the `ssh-agent` service;
> - the Rust toolchain and C compiler `DEV.md` "Build prerequisites" names: stable Rust, edition 2024, and the MSVC Build Tools;
> - a Windows account that can approve an administrator prompt as itself, so that a console opened with **Run as administrator** is still you;
> - for `04. HTTPS Sign-In`, a GitHub personal access token that can read `https://github.com/TonyMarkham/Forksmith.git`; GitHub refuses your account password over HTTPS.
>
> The tests change the `ssh-agent` service, the keys the agent holds, `~/.ssh/known_hosts`, Git Credential Manager's saved login for `github.com`, and files under `$env:TEMP\wip-wip-test`.
>
> Each test's teardown puts them back.
>
> Run every command in an ordinary PowerShell 7 console, not one opened with **Run as administrator**, from the repository root, unless a step says otherwise.
>
> A result with a marching red border was worked out from the code, not captured from a run.
>
> When the step did what it should, replace the block's contents with exactly what the run printed and remove `__unverified__` from its fence, in the same edit, or report what the run printed.
>
> When the step failed, leave the block as it is and report the failure.

### 1. Stop any running server

> [!WHY]
>
> One server runs per user, and the client talks to whichever one is running, whatever build started it, so a server left over from another build would answer the tests.
>
> While a debug server runs, Windows also locks `target\debug\wip-wip-server.exe`, and the build in step 2 fails.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue | Stop-Process -Force
```

> [!WARNING]
>
> If it prints an error that ends `Access is denied`, the server was started as administrator.
>
> Stop it from an elevated console, then close that console.
>
> > [!ELEVATED]
> >
> > > [!NOTE]
> > >
> > > Open a PowerShell 7 console with **Run as administrator** and approve the prompt.
> >
> > > [!IMPORTANT]
> > >
> > > Run in: an elevated console.
> >
> > ```powershell shell-windows
> > Get-Process wip-wip-server -ErrorAction SilentlyContinue | Stop-Process -Force
> > ```
> >
> > ```text expected-result __unverified__
> > ```

```text expected-result
```

### 2. Build the client and server

> [!WHY]
>
> The tests run the debug build, `target\debug\client.exe`, which starts `target\debug\wip-wip-server.exe` from its own folder.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
cargo build --workspace --quiet
```

> [!WARNING]
>
> If it fails because it cannot remove or replace `target\debug\wip-wip-server.exe`, a server is still running: go back to step 1.
>
> If it fails for want of a C compiler or linker, install what `DEV.md` "Build prerequisites" names.

```text expected-result
```

### 3. Check the SSH agent is running

> [!WHY]
>
> The server signs in over SSH with the agent's keys only, and on Windows it looks for the agent at `\\.\pipe\openssh-ssh-agent`, the `ssh-agent` service's pipe.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
(Get-Service ssh-agent).Status
```

> [!WARNING]
>
> If it prints `Stopped`, start the service from an elevated console, then run this step again.
>
> `DEV.md` "SSH setup for `get-branches`" step 1 needs the agent running with your key loaded.
>
> > [!ELEVATED]
> >
> > > [!NOTE]
> > >
> > > Open a PowerShell 7 console with **Run as administrator** and approve the prompt.
> >
> > > [!IMPORTANT]
> > >
> > > Run in: an elevated console.
> >
> > ```powershell shell-windows
> > Start-Service ssh-agent
> > ```
> >
> > ```text expected-result __unverified__
> > ```

```text expected-result
Running
```

### 4. Check the agent holds your key

> [!WHY]
>
> The SSH tests sign in with `~/.ssh/id_ed25519` through the agent, never from the key file.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
[bool](@(ssh-add -l) -match [regex]::Escape((ssh-keygen -lf "$HOME\.ssh\id_ed25519.pub").Split(' ')[1]))
```

> [!WARNING]
>
> If it prints `False`, load the key with `ssh-add $HOME\.ssh\id_ed25519`, as `DEV.md` "Troubleshooting SSH" says for an agent that holds no keys, then run this step again.

```text expected-result
True
```

### 5. Check GitHub's host key is known

> [!WHY]
>
> libgit2 checks `~/.ssh/known_hosts` and refuses a host that is not in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-keygen -F github.com | Where-Object { $_ -notlike '#*' }
```

> [!WARNING]
>
> If it prints nothing, run `ssh -T git@github.com` and answer `yes`, after comparing the fingerprint it shows with the ones on GitHub's "GitHub's SSH key fingerprints" page, as `DEV.md` "SSH setup for `get-branches`" step 3 says.

```text expected-result
github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl
github.com ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABgQCj7ndNxQowgcQnjshcLrqPEiiphnt+VTTvDP6mHBL9j1aNUkY4Ue1gvwnGLVlOhGeYrnZaMgRK6+PKCUXaDbC7qtbW8gIkhL7aGCsOr/C56SJMy/BCZfxd1nWzAOxSDPgVsmerOBYfNqltV9/hWCqBywINIR+5dIg6JTJ72pcEpEjcYgXkE2YEFXV1JHnsKgbLWNlhScqb2UmyRkQyytRLtL+38TGxkxCflmO+5Z8CSSNY7GidjMIZ7Q4zMjA2n1nGrlTDkzwDCsw+wqFPGQA179cnfGWOWRVruj16z6XyvxvjJwbz0wQZ75XK5tKSb7FNyeIEs4TT4jk+S4dhPeAUC5y+bDYirYgM4GC7uEnztnZyaVWQ7B381AK4Qdrwt51ZqExKbQpTUNn+EjqoTwvqNj4kqx5QUCI0ThS/YkOxJCXmPUWZbhjpCg56i+2aB6CmK2JGhn57K5mj0MNdBXA4/WnwH6XoPWJzK5Nyu2zB3nAZp+S5hpQs+p1vN1/wsjk=
github.com ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBEmKSENjQEezOmxkZMy7opKgwFB9nkt5YRrYMjNuG5N87uRgg6CLrbo5wAdT/y6v0mKV0U2w0WZ2YB/++Tpockg=
```

### 6. Check GitHub accepts your key

> [!WHY]
>
> GitHub rejects a key that is not registered as an Authentication Key on the account, even for a public repository.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh -T git@github.com
```

> [!WARNING]
>
> If it prints `Permission denied (publickey)`, register `~/.ssh/id_ed25519.pub` on GitHub under **Settings → SSH and GPG keys** as an Authentication Key, as `DEV.md` "SSH setup for `get-branches`" step 2 says, then run this step again.

```text expected-result
Hi TonyMarkham! You've successfully authenticated, but GitHub does not provide shell access.
```

### 7. Check Git Credential Manager has a saved login

> [!WHY]
>
> The HTTPS tests start from a saved login for `github.com`, and their teardowns compare against it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git credential-manager github list
```

> [!WARNING]
>
> If it prints nothing, save a login by running `git ls-remote --heads https://github.com/TonyMarkham/Forksmith.git` once and signing in as `TonyMarkham` in the window Git Credential Manager opens, as `DEV.md` "When no login is saved" says, then run this step again.

```text expected-result
TonyMarkham
```

> [!NEXT]
>
> [01. Server](../01-server/README.md)
