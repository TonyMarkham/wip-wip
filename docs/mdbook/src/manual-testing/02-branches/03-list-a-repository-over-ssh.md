# 3. List A Repository Over SSH

> [!PURPOSE]
>
> `client git` lists a repository's branches over SSH, signed in with the SSH agent's key.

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

### 2. Compare the SSH listing with git's HTTPS one

> [!WHY]
>
> The SSH address makes the server sign in with the key the agent holds, and over either transport the repository is the same, so its branches must match what `git ls-remote` shows over HTTPS, as in `2. List A Public Repository Over HTTPS`.

> [!NOTE]
>
> The `ForEach-Object` part turns each line of `git ls-remote` into the client's form, a commit ID, a space and the branch name.
>
> `Compare-Object` prints only the lines that differ between the two listings.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Compare-Object @(.\target\debug\client.exe git git@github.com:TonyMarkham/wip-wip.git) @(git ls-remote --heads https://github.com/TonyMarkham/wip-wip.git | ForEach-Object { $_ -replace '\trefs/heads/', ' ' })
```

```text expected-result
```

> [!TEARDOWN]
>
> [01. Server](../common/teardown/01-server.md)

> [!NEXT]
>
> [4. Refuse An Unknown SSH Host](04-refuse-an-unknown-ssh-host.md)
