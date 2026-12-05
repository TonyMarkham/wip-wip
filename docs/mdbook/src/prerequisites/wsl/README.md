# WSL

> [!PURPOSE]
>
> Check that a current WSL is installed.

## Check

### 1. Check the WSL version

> [!WHY]
>
> The check passes only when `wsl.exe` exists and `wsl.exe --version`
> succeeds. Its version lines are discarded: inside a block, PowerShell shows
> them with a blank between every character.

> [!WARNING]
>
> If it prints `FAIL: WSL is missing or out of date`, do
> [Install WSL](install-wsl.md).

```powershell shell-windows
& {
    $Found = [bool](Get-Command wsl.exe -ErrorAction SilentlyContinue)
    if ($Found) {
        $null = wsl.exe --version
        $Found = $LASTEXITCODE -eq 0
    }
    if ($Found) {
        'PASS: WSL is installed and current'
    } else {
        'FAIL: WSL is missing or out of date'
    }
}
```

```text expected-result
PASS: WSL is installed and current
```

> [!NEXT]
>
> [Distro](../distro/README.md)
