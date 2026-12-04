# 08. HTTPS Clone Setup

> [!PURPOSE]
>
> Clones the private repository over HTTPS into `$env:TEMP\wip-wip-test\forksmith` while the saved login still works, then records the GitHub logins Git Credential Manager has saved and signs `TonyMarkham` out.

### 1. Check nothing from an earlier run is in the way

> [!WHY]
>
> The clone and the record go in `$env:TEMP\wip-wip-test`, and the teardown deletes that folder, so the folder must not exist yet.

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
> The clone and the record go in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Clone the private repository

> [!WHY]
>
> The test fetches into this clone, and cloning needs the saved login, so it comes before step 5 signs you out.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git clone --quiet https://github.com/TonyMarkham/Forksmith.git "$env:TEMP\wip-wip-test\forksmith"
```

> [!NOTE]
>
> No prompt and no sign-in window appear.

```text expected-result
```

### 4. Record the saved GitHub logins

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

### 5. Sign `TonyMarkham` out of Git Credential Manager

> [!WHY]
>
> The test needs git's credential helper to have no login to give, which `DEV.md` "HTTPS setup for `get-branches`" says this does; `gh auth logout` does not.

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

### 6. Check no GitHub login is saved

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
