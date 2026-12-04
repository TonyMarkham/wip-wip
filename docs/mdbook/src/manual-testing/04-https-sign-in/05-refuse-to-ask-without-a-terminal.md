# 5. Refuse To Ask Without A Terminal

> [!PURPOSE]
>
> With standard input piped, the client asks for nothing and says standard input is not a terminal to ask on.

> [!SETUP]
>
> [07. HTTPS Login](../common/setup/07-https-login.md)

### 1. List the private repository's branches with standard input piped

> [!WHY]
>
> No login is saved, and with standard input piped there is no terminal to ask you on.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
'' | .\target\debug\client.exe git https://github.com/TonyMarkham/Forksmith.git
```

> [!NOTE]
>
> No prompt shows.
>
> The part in square brackets is where in the client's source the error was raised, so it changes when that code changes.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git needs a login, and git's credential helper has none saved, and stdin isn't a terminal to ask for one on [crates\client\src\sign_in\login_prompt.rs:28:20]
```

> [!TEARDOWN]
>
> [09. HTTPS Login](../common/teardown/09-https-login.md)

> [!NEXT]
>
> [6. Fetch Asks For A Login Too](06-fetch-asks-for-a-login-too.md)
