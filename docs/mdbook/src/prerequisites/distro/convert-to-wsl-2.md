# Convert to WSL 2

> [!PURPOSE]
>
> Convert the default distro to WSL 2, when
> [Check the default distro](README.md#1-check-the-default-distro) printed
> `FAIL: … runs under WSL 1`.

## Convert

### 1. Convert the default distro to WSL 2

```powershell shell-windows
wsl.exe --set-version (wsl.exe --exec printenv WSL_DISTRO_NAME) 2
```

> [!EXPECTED]
>
> The conversion runs and reports that it completed.

### 2. Check again

Run [Check the default distro](README.md#1-check-the-default-distro) again.
