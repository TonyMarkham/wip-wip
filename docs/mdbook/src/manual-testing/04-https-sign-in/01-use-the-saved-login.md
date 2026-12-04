# 1. Use The Saved Login

> [!PURPOSE]
>
> With a login saved in Git Credential Manager, `client git` lists the private repository's branches without asking for anything.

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
> The server takes the login from git's credential helper, so the client has nothing to ask, and the branches must match what `git ls-remote` shows with the same saved login.

> [!NOTE]
>
> The `ForEach-Object` part turns each line of `git ls-remote` into the client's form, a commit ID, a space and the branch name.
>
> `Compare-Object` prints only the lines that differ between the two listings, and any prompt would print too.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Compare-Object @(.\target\debug\client.exe git https://github.com/TonyMarkham/Forksmith.git) @(git ls-remote --heads https://github.com/TonyMarkham/Forksmith.git | ForEach-Object { $_ -replace '\trefs/heads/', ' ' })
```

```text expected-result
```

> [!TEARDOWN]
>
> [01. Server](../common/teardown/01-server.md)

> [!NEXT]
>
> [2. Ask For A Login When None Is Saved](02-ask-for-a-login-when-none-is-saved.md)
