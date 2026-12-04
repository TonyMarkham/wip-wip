# 4. Give Up After Three Refused Logins

> [!PURPOSE]
>
> After GitHub refuses three logins in a row, the client stops asking and says the login was refused after 3 logins.

> [!SETUP]
>
> [07. HTTPS Login](../common/setup/07-https-login.md)

### 1. List the private repository's branches

> [!WHY]
>
> No login is saved, so the client asks for one.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe git https://github.com/TonyMarkham/Forksmith.git
```

```text expected-result
https://github.com/TonyMarkham/Forksmith.git needs a login, and git's credential helper has none saved.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 2. Type `TonyMarkham` and press Enter

> [!WHY]
>
> This starts the first login.

```text expected-result
Password or token for TonyMarkham: 
```

### 3. Type `wip-wip-wrong-token` and press Enter

> [!WHY]
>
> This is the first refused login.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git refused that login.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 4. Type `TonyMarkham` and press Enter

> [!WHY]
>
> This starts the second login.

```text expected-result
Password or token for TonyMarkham: 
```

### 5. Type `wip-wip-wrong-token` and press Enter

> [!WHY]
>
> This is the second refused login, so the client must still ask again.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git refused that login.
Username for https://github.com/TonyMarkham/Forksmith.git: 
```

### 6. Type `TonyMarkham` and press Enter

> [!WHY]
>
> This starts the third login.

```text expected-result
Password or token for TonyMarkham: 
```

### 7. Type `wip-wip-wrong-token` and press Enter

> [!WHY]
>
> This is the third refused login, after which the client must stop asking.

> [!NOTE]
>
> No further prompt follows.
>
> The part in square brackets is where in the client's source the error was raised, so it changes when that code changes.

```text expected-result
https://github.com/TonyMarkham/Forksmith.git refused that login, after 3 logins [crates\client\src\sign_in\with_logins.rs:50:17]
```

> [!TEARDOWN]
>
> [09. HTTPS Login](../common/teardown/09-https-login.md)

> [!NEXT]
>
> [5. Refuse To Ask Without A Terminal](05-refuse-to-ask-without-a-terminal.md)
