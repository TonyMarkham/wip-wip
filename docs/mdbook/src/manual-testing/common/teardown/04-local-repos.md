# 04. Local Repos Teardown

> [!PURPOSE]
>
> Stops the server and deletes `$env:TEMP\wip-wip-test` with the three repositories the setup made.

### 1. Stop the server

> [!WHY]
>
> The next test must start with no server running.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue | Stop-Process -Force
```

```text expected-result
```

### 2. Check no server is running

> [!WHY]
>
> No server may be left using the repositories when they are deleted.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

```text expected-result
```

### 3. Delete the test folder

> [!WHY]
>
> The setup made `$env:TEMP\wip-wip-test` after checking it did not exist, so everything in it belongs to this test.

> [!NOTE]
>
> If your console is still inside `$env:TEMP\wip-wip-test`, run `Set-Location` back to the repository root first: Windows does not delete a folder a console is in.

> [!CAUTION]
>
> This deletes `$env:TEMP\wip-wip-test` and everything in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
if (Test-Path "$env:TEMP\wip-wip-test") { Remove-Item -Recurse -Force "$env:TEMP\wip-wip-test" }
```

```text expected-result
```

### 4. Check the test folder is gone

> [!WHY]
>
> This confirms the machine is back as `00. Before You Start` left it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Test-Path "$env:TEMP\wip-wip-test"
```

```text expected-result
False
```
