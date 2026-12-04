# 2. List A Public Repository Over HTTPS

> [!PURPOSE]
>
> `client git` lists a public repository's branches over HTTPS without asking for a login.

> [!SETUP]
>
> No setup is needed.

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
> A public repository needs no login, so the client must list its branches without asking, and they must match what `git ls-remote` shows.

> [!NOTE]
>
> The `ForEach-Object` part turns each line of `git ls-remote` into the client's form, a commit ID, a space and the branch name.
>
> `Compare-Object` prints only the lines that differ between the two listings, and any prompt would print too.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Compare-Object @(.\target\debug\client.exe git https://github.com/TonyMarkham/wip-wip.git) @(git ls-remote --heads https://github.com/TonyMarkham/wip-wip.git | ForEach-Object { $_ -replace '\trefs/heads/', ' ' })
```

```text expected-result
```

> [!TEARDOWN]
>
> [01. Server](../common/teardown/01-server.md)

> [!NEXT]
>
> [3. List A Repository Over SSH](03-list-a-repository-over-ssh.md)
