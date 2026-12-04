# 07. HTTPS Login Setup

> [!PURPOSE]
>
> Records the GitHub logins Git Credential Manager has saved, then signs `TonyMarkham` out, so no login is saved for `github.com`.

### 1. Check nothing from an earlier run is in the way

> [!WHY]
>
> The record goes in `$env:TEMP\wip-wip-test`, and the teardown deletes that folder, so the folder must not exist yet.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Test-Path "$env:TEMP\wip-wip-test"
```

> [!WARNING]
>
> If it prints `True`, stop here: an earlier test's teardown did not finish.
>
> Run the teardown of the test that made the folder, then start this setup again.

```text expected-result
False
```

### 2. Create the test folder

> [!WHY]
>
> The record goes in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Record the saved GitHub logins

> [!WHY]
>
> The teardown signs in again and compares the saved logins with this record.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git credential-manager github list | Tee-Object -FilePath "$env:TEMP\wip-wip-test\gcm-github-list.txt"
```

```text expected-result
TonyMarkham
```

### 4. Sign `TonyMarkham` out of Git Credential Manager

> [!WHY]
>
> The tests need git's credential helper to have no login to give, which `DEV.md` "HTTPS setup for `get-branches`" says this does; `gh auth logout` does not.

> [!CAUTION]
>
> This deletes the saved login for `github.com`.
>
> The teardown signs you in again through Git Credential Manager's sign-in window.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git credential-manager github logout TonyMarkham
```

```text expected-result
```

### 5. Check no GitHub login is saved

> [!WHY]
>
> This confirms the test starts with no saved login.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git credential-manager github list
```

```text expected-result
```
