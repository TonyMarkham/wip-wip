# 1. List A Local Repository's Branches

> [!PURPOSE]
>
> `client git` with a local repository's path prints one line per branch, its full commit ID and its name, matching what git itself shows.

> [!SETUP]
>
> [02. Local Repos](../common/setup/02-local-repos.md)

### 1. Start the server

> [!WHY]
>
> Later steps read the client's output, which works only once a server is running: a server started by a client whose output is read keeps that output open, and the command never ends.

> [!NOTE]
>
> The number after `pid` is the server's process ID, and differs from run to run.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe health
```

```text expected-result
server: running, pid 12345
```

### 2. Compare the client's listing with git's

> [!WHY]
>
> A local path needs no sign-in, so this shows the listing on its own, and git's own listing of the bare repository is what it must match.

> [!NOTE]
>
> `Compare-Object` prints only the lines that differ between the two listings.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Compare-Object @(.\target\debug\client.exe git "$env:TEMP\wip-wip-test\origin.git") @(git -C "$env:TEMP\wip-wip-test\origin.git" for-each-ref refs/heads --format='%(objectname) %(refname:short)')
```

```text expected-result
```

> [!TEARDOWN]
>
> [04. Local Repos](../common/teardown/04-local-repos.md)

> [!NEXT]
>
> [2. List A Public Repository Over HTTPS](02-list-a-public-repository-over-https.md)
