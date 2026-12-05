# Install a Distro

> [!PURPOSE]
>
> Install a distro, when
> [Check the default distro](README.md#1-check-the-default-distro) printed
> `FAIL: no WSL distro is installed`.

## Install

### 1. Install Ubuntu

> [!WHY]
>
> `Ubuntu-24.04` is one of the distros `wsl.exe --list --online` offers. Any
> `x86_64` distro works.

```powershell shell-windows
wsl.exe --install -d Ubuntu-24.04
```

> [!EXPECTED]
>
> The distro downloads, starts, and asks for a Linux user name and password.
> Create them, then type `exit`.

### 2. Check again

Run [Check the default distro](README.md#1-check-the-default-distro) again.
