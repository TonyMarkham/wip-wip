# 03. Known Hosts Setup

> [!PURPOSE]
>
> Removes `github.com` from `~/.ssh/known_hosts`, after keeping copies of `~/.ssh/known_hosts` and `~/.ssh/known_hosts.old` for the teardown to put back.

### 1. Check nothing from an earlier run is in the way

> [!WHY]
>
> The copies go in `$env:TEMP\wip-wip-test`, and the teardown deletes that folder, so the folder must not exist yet.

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
> The copies and the record go in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Copy `~/.ssh/known_hosts`

> [!WHY]
>
> Step 6 changes it, and the teardown puts this copy back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Copy-Item "$HOME\.ssh\known_hosts" "$env:TEMP\wip-wip-test\known_hosts"
```

```text expected-result
```

### 4. Record whether `~/.ssh/known_hosts.old` exists

> [!WHY]
>
> Step 6 writes `~/.ssh/known_hosts.old`, so the teardown deletes it only if it did not exist before.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Test-Path "$HOME\.ssh\known_hosts.old" | Set-Content -Path "$env:TEMP\wip-wip-test\known_hosts.old-existed.txt"
```

```text expected-result
```

### 5. Copy `~/.ssh/known_hosts.old` when it exists

> [!WHY]
>
> Step 6 replaces it, and the teardown puts this copy back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
if (Test-Path "$HOME\.ssh\known_hosts.old") { Copy-Item "$HOME\.ssh\known_hosts.old" "$env:TEMP\wip-wip-test\known_hosts.old" }
```

```text expected-result
```

### 6. Remove `github.com` from `~/.ssh/known_hosts`

> [!WHY]
>
> The test needs GitHub's host key to be unknown.

> [!CAUTION]
>
> This removes every `github.com` entry from `~/.ssh/known_hosts` and replaces `~/.ssh/known_hosts.old`.
>
> Steps 3 to 5 kept what the teardown needs to put both back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-keygen -R github.com -f "$HOME\.ssh\known_hosts" 2>&1 | ForEach-Object { "$_".Replace($HOME, '~') } | Where-Object { $_ -notlike '#*' }
```

> [!NOTE]
>
> The `ForEach-Object` part shows your home folder as `~`, and the `Where-Object` part drops the lines naming which lines of the file held `github.com`, which differ from machine to machine.

```text expected-result
~\.ssh\known_hosts updated.
Original contents retained as ~\.ssh\known_hosts.old
```

### 7. Check `github.com` is no longer known

> [!WHY]
>
> This confirms the test starts with GitHub's host key unknown.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-keygen -F github.com
```

```text expected-result
```
