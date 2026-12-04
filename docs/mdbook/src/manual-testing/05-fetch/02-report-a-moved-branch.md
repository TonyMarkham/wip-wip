# 2. Report A Moved Branch

> [!PURPOSE]
>
> After a new commit is pushed to `main`, a fetch prints one line: the old commit, the new commit, and `refs/remotes/origin/main`.

> [!SETUP]
>
> [02. Local Repos](../common/setup/02-local-repos.md)

### 1. Start the server with a fetch into the clone

> [!WHY]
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
> `main` must move on in the bare repository, and this is the commit it moves to.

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

### 6. Fetch into the clone

> [!WHY]
>
> `main` moved, so the fetch must report one moved ref, from the old commit to the new one.

> [!NOTE]
>
> The `-replace` parts show the two commit IDs as `OLD` and `NEW`, and any other ID unchanged.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
(.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\clone") -replace $old, 'OLD' -replace $new, 'NEW'
```

```text expected-result
OLD NEW refs/remotes/origin/main
```

### 7. Show where the clone's `origin/main` points now

> [!WHY]
>
> The new commit the fetch reported must be where git now has `origin/main`.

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
> [3. Report A New Branch](03-report-a-new-branch.md)
