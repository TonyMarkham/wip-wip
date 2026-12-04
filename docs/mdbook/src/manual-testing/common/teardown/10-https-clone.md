# 10. HTTPS Clone Teardown

> [!PURPOSE]
>
> Signs `TonyMarkham` in to Git Credential Manager again, compares the saved GitHub logins with the setup's record, and deletes `$env:TEMP\wip-wip-test` with the clone.

### 1. Stop the server

> [!WHY]
>
> The next test must start with no server running, and no server may be left using the clone when it is deleted.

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
> This confirms the server is gone before the login comes back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

```text expected-result
```

### 3. Sign in again through git

> [!WHY]
>
> The setup signed you out after cloning, so signing in is undone first.
>
> With no login saved, git asks Git Credential Manager, which opens its sign-in and saves the login, as `DEV.md` "When no login is saved" describes.

> [!NOTE]
>
> Git Credential Manager opens a sign-in window: sign in as `TonyMarkham`.
>
> If the setup stopped before signing you out, no window opens.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
[bool](git ls-remote --heads https://github.com/TonyMarkham/Forksmith.git)
```

```text expected-result
True
```

### 4. Compare the saved GitHub logins with the record

> [!WHY]
>
> This confirms Git Credential Manager holds the logins it held before the setup.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Compare-Object (Get-Content "$env:TEMP\wip-wip-test\gcm-github-list.txt") (git credential-manager github list)
```

```text expected-result
```

### 5. Delete the test folder

> [!WHY]
>
> The setup made `$env:TEMP\wip-wip-test` after checking it did not exist, so everything in it, the clone included, belongs to this test.

> [!CAUTION]
>
> This deletes `$env:TEMP\wip-wip-test` and everything in it, including the clone and the record.
>
> Run it only after step 4 printed nothing.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
if (Test-Path "$env:TEMP\wip-wip-test") { Remove-Item -Recurse -Force "$env:TEMP\wip-wip-test" }
```

```text expected-result
```

### 6. Check the test folder is gone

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
