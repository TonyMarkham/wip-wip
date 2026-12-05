# Distro

> [!PURPOSE]
>
> Check that WSL has a default distro, and that it runs under WSL 2 on
> `x86_64`.

The server is built only for `x86_64-unknown-linux-musl`. musl links it
statically, so it runs in any `x86_64` distro, whatever its C library.

## Check

### 1. Check the default distro

> [!WHY]
>
> Each `wsl.exe --exec` runs one program in the default distro.
> `WSL_DISTRO_NAME` is set by WSL in every distro. A WSL 2 kernel's release
> name ends in `WSL2`, and the client runs the same `uname -m` check before it
> installs the server.

> [!WARNING]
>
> - If it prints `FAIL: no WSL distro is installed`, do
>   [Install a Distro](install-a-distro.md).
> - If it prints `FAIL: … runs under WSL 1`, do
>   [Convert to WSL 2](convert-to-wsl-2.md).
> - If it prints `FAIL: … not x86_64`: the server is built only for
>   `x86_64`. If another installed distro is `x86_64`, go on to the next
>   page, and in [Use](../../use/README.md) connect to that distro. Otherwise
>   the POC cannot run on this machine.

```powershell shell-windows
& {
    $Distro = wsl.exe --exec printenv WSL_DISTRO_NAME
    $Found = $LASTEXITCODE -eq 0
    $Kernel = wsl.exe --exec uname -r
    $Arch = wsl.exe --exec uname -m
    if (-not $Found) {
        'FAIL: no WSL distro is installed'
    } elseif ($Kernel -notlike '*WSL2') {
        "FAIL: $Distro runs under WSL 1"
    } elseif ($Arch -ne 'x86_64') {
        "FAIL: $Distro is $Arch, not x86_64"
    } else {
        "PASS: $Distro runs under WSL 2 on x86_64"
    }
}
```

> [!NOTE]
>
> It shows your default distro's name. Starting a stopped distro takes a few
> seconds.

```text expected-result
PASS: Ubuntu-26.04 runs under WSL 2 on x86_64
```

> [!NEXT]
>
> [MSVC Build Tools](../msvc/README.md)
