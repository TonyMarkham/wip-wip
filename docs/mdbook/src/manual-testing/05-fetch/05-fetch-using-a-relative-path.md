# 5. Fetch Using A Relative Path

> [!PURPOSE]
>
> Run from inside a clone, `client fetch .` fetches that clone, though the server's working folder is not the client's.

> [!SETUP]
>
> [02. Local Repos](../common/setup/02-local-repos.md)

### 1. Start the server from the repository root with a fetch into the clone

> [!WHY]
>
> The server keeps the working folder of the client that started it, so it must be started from somewhere other than the clone.
>
> Later steps read the client's output, which works only once a server is running: a server started by a client whose output is read keeps that output open, and the command never ends.
>
> Nothing has been pushed since the setup made the clone, so the fetch changes nothing.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\clone"
```

```text expected-result
already up to date
```

### 2. Record where the clone's `origin/main` points

> [!WHY]
>
> This is the old commit the fetch must report.
>
> `$old` keeps it, so later steps can show it as `OLD`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
($old = git -C "$env:TEMP\wip-wip-test\clone" rev-parse refs/remotes/origin/main) -match '^[0-9a-f]{40}$'
```

```text expected-result
True
```

### 3. Make a new commit in the second clone

> [!WHY]
>
> With something new to fetch, the fetch's output shows which repository it fetched into.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\work" -c user.name=wip-wip-test -c user.email=wip-wip-test@example.invalid commit --allow-empty --quiet -m "Second commit"
```

```text expected-result
```

### 4. Record the new commit

> [!WHY]
>
> This is the new commit the fetch must report, and it must differ from the old one.
>
> `$new` keeps it, so later steps can show it as `NEW`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
($new = git -C "$env:TEMP\wip-wip-test\work" rev-parse HEAD) -match '^[0-9a-f]{40}$' -and $new -ne $old
```

```text expected-result
True
```

### 5. Push it to the bare repository

> [!WHY]
>
> The fetch sees only what the bare repository has.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\work" push --quiet origin main
```

```text expected-result
```

### 6. Fetch `.` from inside the clone

> [!WHY]
>
> `.` means the clone only from the client's working folder, so the client must send the server the clone's full path.
>
> The client is run by its full path, found from the repository root before leaving it, and the console comes back to the repository root afterwards.

> [!NOTE]
>
> The `-replace` parts show the two commit IDs as `OLD` and `NEW`, and any other ID unchanged.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$client = (Resolve-Path .\target\debug\client.exe).Path
Push-Location "$env:TEMP\wip-wip-test\clone"
(& $client fetch .) -replace $old, 'OLD' -replace $new, 'NEW'
Pop-Location
```

```text expected-result
OLD NEW refs/remotes/origin/main
```

### 7. Show where the clone's `origin/main` points now

> [!WHY]
>
> The clone, not some other repository, must have the new commit.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
(git -C "$env:TEMP\wip-wip-test\clone" rev-parse refs/remotes/origin/main) -replace $new, 'NEW'
```

```text expected-result
NEW
```

> [!TEARDOWN]
>
> [04. Local Repos](../common/teardown/04-local-repos.md)

> [!NEXT]
>
> [6. Fetch Over SSH](06-fetch-over-ssh.md)
