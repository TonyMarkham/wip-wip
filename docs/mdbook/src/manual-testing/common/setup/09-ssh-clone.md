# 09. SSH Clone Setup

> [!PURPOSE]
>
> Clones `git@github.com:TonyMarkham/wip-wip.git` into `$env:TEMP\wip-wip-test\wip-wip`.

### 1. Check nothing from an earlier run is in the way

> [!WHY]
>
> The clone goes in `$env:TEMP\wip-wip-test`, and the teardown deletes that folder, so the folder must not exist yet.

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
> The clone goes in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Clone the repository over SSH

> [!WHY]
>
> The test fetches into this clone, and its `origin` must be the SSH address.

> [!NOTE]
>
> If your key has a passphrase, `ssh` may ask for it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git clone --quiet git@github.com:TonyMarkham/wip-wip.git "$env:TEMP\wip-wip-test\wip-wip"
```

```text expected-result
```

### 4. Check the clone's `origin`

> [!WHY]
>
> This confirms the fetch in the test goes over SSH.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\wip-wip" remote get-url origin
```

```text expected-result
git@github.com:TonyMarkham/wip-wip.git
```
