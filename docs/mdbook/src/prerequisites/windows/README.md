# Windows

> [!PURPOSE]
>
> Check that Windows is new enough for WSL 2.

Microsoft's [WSL install guide](https://learn.microsoft.com/en-us/windows/wsl/install)
needs Windows 10 version 2004 or later (build 19041 or later), or Windows 11.

## Check

### 1. Check the Windows build

> [!WARNING]
>
> If it prints `FAIL: Windows build … is older than 19041`, do
> [Update Windows](update-windows.md).

```powershell shell-windows
& {
    $Build = [int](Get-CimInstance Win32_OperatingSystem).BuildNumber
    if ($Build -ge 19041) {
        "PASS: Windows build $Build can run WSL 2"
    } else {
        "FAIL: Windows build $Build is older than 19041"
    }
}
```

> [!NOTE]
>
> It shows your build number.

```text expected-result
PASS: Windows build 26300 can run WSL 2
```

> [!NEXT]
>
> [WSL](../wsl/README.md)
