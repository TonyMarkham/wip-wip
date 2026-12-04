# 3. Ask Again After A Refused Login

> [!PURPOSE]
>
> When GitHub refuses the login you typed, the client says so and asks again, and lists the branches once you give the right token.

> [!SETUP]
>
> [07. HTTPS Login](../common/setup/07-https-login.md)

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

### 2. List the private repository's branches

> [!WHY]
>
> No login is saved, so the client asks for one.
>
> `$branches` keeps the listing for step 7, while the prompts still show.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$branches = @(.\target\debug\client.exe git https://github.com/TonyMarkham/Forksmith.git)
```

```text expected-result
https://github.com/TonyMarkham/Forksmith.git needs a login, and git's credential helper has none saved.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 3. Type `TonyMarkham` and press Enter

> [!WHY]
>
> The login GitHub refuses is this user name with a wrong token.

```text expected-result
Password or token for TonyMarkham: 
```

### 4. Type `wip-wip-wrong-token` and press Enter

> [!WHY]
>
> GitHub refuses this token, and the client must say so and ask again.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git refused that login.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 5. Type `TonyMarkham` again and press Enter

> [!WHY]
>
> This starts the second login.

```text expected-result
Password or token for TonyMarkham: 
```

### 6. Paste your personal access token and press Enter

> [!WHY]
>
> A refused login must not stop the client from accepting a right one.

> [!WARNING]
>
> Paste a personal access token, not your GitHub password, though the prompt asks for either.
>
> GitHub refuses account passwords over HTTPS, as `DEV.md` says, so a password is refused like a wrong token.

> [!NOTE]
>
> Nothing you paste shows after the prompt, and the command then ends with nothing more printed.

```text expected-result
```

### 7. Check the listing

> [!WHY]
>
> The right token lets the server read the repository, so the listing must hold at least one branch, each line a full commit ID, a space and a branch name.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$branches.Count -gt 0 -and ($branches -notmatch '^[0-9a-f]{40} \S+$').Count -eq 0
```

```text expected-result
True
```

> [!TEARDOWN]
>
> [09. HTTPS Login](../common/teardown/09-https-login.md)

> [!NEXT]
>
> [4. Give Up After Three Refused Logins](04-give-up-after-three-refused-logins.md)
