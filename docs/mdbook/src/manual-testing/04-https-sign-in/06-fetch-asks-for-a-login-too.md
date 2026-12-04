# 6. Fetch Asks For A Login Too

> [!PURPOSE]
>
> With no login saved, `client fetch` into a clone of the private repository asks for a login the same way `client git` does.

> [!SETUP]
>
> [08. HTTPS Clone](../common/setup/08-https-clone.md)

### 1. Fetch into the clone

> [!WHY]
>
> The clone's `origin` is the private repository, and no login is saved, so the client must ask for one.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\forksmith"
```

> [!NOTE]
>
> The second line is a prompt, so the cursor waits at its end.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git needs a login, and git's credential helper has none saved.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 2. Type `TonyMarkham` and press Enter

> [!WHY]
>
> After the user name, the client asks for the password or token.

```text expected-result
Password or token for TonyMarkham: 
```

### 3. Paste your personal access token and press Enter

> [!WHY]
>
> With the token the fetch signs in, and nothing has changed since the setup cloned the repository.

> [!WARNING]
>
> Paste a personal access token, not your GitHub password, though the prompt asks for either.
>
> GitHub refuses account passwords over HTTPS, as `DEV.md` says, so a password is refused like a wrong token.

> [!NOTE]
>
> Nothing you paste shows after the prompt.

```text expected-result
already up to date
```

> [!TEARDOWN]
>
> [10. HTTPS Clone](../common/teardown/10-https-clone.md)

> [!NEXT]
>
> [05. Fetch](../05-fetch/README.md)
