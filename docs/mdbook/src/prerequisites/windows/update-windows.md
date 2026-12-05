# Update Windows

> [!PURPOSE]
>
> Update Windows to build 19041 or later, when
> [Check the Windows build](README.md#1-check-the-windows-build) printed
> `FAIL`.

## Update

### 1. Update Windows

> [!WHY]
>
> Windows Update is the supported way to move to a newer Windows 10 or 11
> release. Install every update it offers, restarting when asked, until it
> offers no more.

```powershell shell-windows
Start-Process ms-settings:windowsupdate
```

> [!EXPECTED]
>
> Settings opens at Windows Update.

### 2. Check again

Run [Check the Windows build](README.md#1-check-the-windows-build) again.
