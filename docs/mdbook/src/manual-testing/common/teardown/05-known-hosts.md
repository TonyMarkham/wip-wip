# 05. Known Hosts Teardown

> [!PURPOSE]
>
> Puts back `~/.ssh/known_hosts` and `~/.ssh/known_hosts.old` as the setup found them, and deletes `$env:TEMP\wip-wip-test`.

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
> This confirms the server is gone before the files it read are put back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

```text expected-result
```

### 3. Put `~/.ssh/known_hosts.old` back

> [!WHY]
>
> The setup's `ssh-keygen -R` replaced it, or made it where there was none.

> [!NOTE]
>
> This puts back the setup's copy when the setup recorded `True`, and deletes `~/.ssh/known_hosts.old` when it recorded `False`.
>
> If the setup stopped before recording, it does neither.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$existed = Get-Content "$env:TEMP\wip-wip-test\known_hosts.old-existed.txt" -ErrorAction SilentlyContinue
if ($existed -eq 'True' -and (Test-Path "$env:TEMP\wip-wip-test\known_hosts.old")) { Copy-Item "$env:TEMP\wip-wip-test\known_hosts.old" "$HOME\.ssh\known_hosts.old" -Force } elseif ($existed -eq 'False') { Remove-Item "$HOME\.ssh\known_hosts.old" -ErrorAction SilentlyContinue }
```

```text expected-result
```

### 4. Put `~/.ssh/known_hosts` back

> [!WHY]
>
> The setup's copy holds the `github.com` entries the setup removed.

> [!NOTE]
>
> If the setup stopped before copying the file, it never changed it, and this does nothing.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
if (Test-Path "$env:TEMP\wip-wip-test\known_hosts") { Copy-Item "$env:TEMP\wip-wip-test\known_hosts" "$HOME\.ssh\known_hosts" -Force }
```

```text expected-result
```

### 5. Check `github.com` is known again

> [!WHY]
>
> This confirms `~/.ssh/known_hosts` is back as `00. Before You Start` left it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-keygen -F github.com | Where-Object { $_ -notlike '#*' }
```

```text expected-result
github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl
github.com ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABgQCj7ndNxQowgcQnjshcLrqPEiiphnt+VTTvDP6mHBL9j1aNUkY4Ue1gvwnGLVlOhGeYrnZaMgRK6+PKCUXaDbC7qtbW8gIkhL7aGCsOr/C56SJMy/BCZfxd1nWzAOxSDPgVsmerOBYfNqltV9/hWCqBywINIR+5dIg6JTJ72pcEpEjcYgXkE2YEFXV1JHnsKgbLWNlhScqb2UmyRkQyytRLtL+38TGxkxCflmO+5Z8CSSNY7GidjMIZ7Q4zMjA2n1nGrlTDkzwDCsw+wqFPGQA179cnfGWOWRVruj16z6XyvxvjJwbz0wQZ75XK5tKSb7FNyeIEs4TT4jk+S4dhPeAUC5y+bDYirYgM4GC7uEnztnZyaVWQ7B381AK4Qdrwt51ZqExKbQpTUNn+EjqoTwvqNj4kqx5QUCI0ThS/YkOxJCXmPUWZbhjpCg56i+2aB6CmK2JGhn57K5mj0MNdBXA4/WnwH6XoPWJzK5Nyu2zB3nAZp+S5hpQs+p1vN1/wsjk=
github.com ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBEmKSENjQEezOmxkZMy7opKgwFB9nkt5YRrYMjNuG5N87uRgg6CLrbo5wAdT/y6v0mKV0U2w0WZ2YB/++Tpockg=
```

### 6. Delete the test folder

> [!WHY]
>
> The setup made `$env:TEMP\wip-wip-test` after checking it did not exist, so everything in it belongs to this test.

> [!CAUTION]
>
> This deletes `$env:TEMP\wip-wip-test` and everything in it, including the copies of `known_hosts` and `known_hosts.old`.
>
> Run it only after step 5 found `github.com`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
if (Test-Path "$env:TEMP\wip-wip-test") { Remove-Item -Recurse -Force "$env:TEMP\wip-wip-test" }
```

```text expected-result
```

### 7. Check the test folder is gone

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
