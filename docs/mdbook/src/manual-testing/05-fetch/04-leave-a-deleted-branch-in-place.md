# 4. Leave A Deleted Branch In Place

> [!PURPOSE]
>
> After a branch is deleted from the remote, a fetch prints `already up to date` and leaves the clone's remote-tracking ref for it, because fetch does not prune.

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

### 2. Push a branch from the second clone

> [!WHY]
>
> The clone must know a branch before the branch can be deleted from under it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\work" push --quiet origin main:refs/heads/old-branch
```

```text expected-result
```

### 3. Fetch the branch into the clone

> [!WHY]
>
> This gives the clone a remote-tracking ref for the branch.

> [!NOTE]
>
> The `-replace` part shows the branch's commit ID, read from the bare repository, as `NEW`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
(.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\clone") -replace (git -C "$env:TEMP\wip-wip-test\origin.git" rev-parse refs/heads/old-branch), 'NEW'
```

```text expected-result
(none) NEW refs/remotes/origin/old-branch
```

### 4. Delete the branch from the bare repository

> [!WHY]
>
> The remote no longer has the branch the clone knows.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\origin.git" branch --quiet -D old-branch
```

```text expected-result
```

### 5. Fetch into the clone again

> [!WHY]
>
> Fetch does not prune, so the deleted branch changes nothing in the clone.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\clone"
```

```text expected-result
already up to date
```

### 6. List the clone's remote-tracking branches

> [!WHY]
>
> The deleted branch's remote-tracking ref must still be there.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\clone" branch -r
```

```text expected-result
  origin/HEAD -> origin/main
  origin/main
  origin/old-branch
```

> [!TEARDOWN]
>
> [04. Local Repos](../common/teardown/04-local-repos.md)

> [!NEXT]
>
> [5. Fetch Using A Relative Path](05-fetch-using-a-relative-path.md)
