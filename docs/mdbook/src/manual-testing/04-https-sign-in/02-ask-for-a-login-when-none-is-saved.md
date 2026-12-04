# 2. Ask For A Login When None Is Saved

> [!PURPOSE]
>
> With no login saved, `client git` says so and asks for a user name and a password or token, without showing what is typed, then lists the branches with them.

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
> The credential helper has no login to give, so the client must ask you for one.
>
> `$branches` keeps the listing for step 5, while the prompts still show.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$branches = @(.\target\debug\client.exe git https://github.com/TonyMarkham/Forksmith.git)
```

> [!NOTE]
>
> The second line is a prompt, so the cursor waits at its end.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git needs a login, and git's credential helper has none saved.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 3. Type `TonyMarkham` and press Enter

> [!WHY]
>
> After the user name, the client asks for the password or token.

```text expected-result
Password or token for TonyMarkham: 
```

### 4. Paste your personal access token and press Enter

> [!WHY]
>
> The token must not show on the screen.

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

### 5. Check the listing

> [!WHY]
>
> With the token GitHub lets the server read the repository, so the listing must hold at least one branch, each line a full commit ID, a space and a branch name.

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
> [3. Ask Again After A Refused Login](03-ask-again-after-a-refused-login.md)
