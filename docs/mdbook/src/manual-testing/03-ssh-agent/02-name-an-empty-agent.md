# 2. Name An Empty Agent

> [!PURPOSE]
>
> With every key removed from the SSH agent, the client says the agent holds no keys.

> [!SETUP]
>
> [05. Empty Agent](../common/setup/05-empty-agent.md)

### 1. List the repository's branches over SSH

> [!WHY]
>
> The agent answers but has no key to sign in with, and the client must say so.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe git git@github.com:TonyMarkham/wip-wip.git
```

> [!NOTE]
>
> The part in square brackets is where in the client's source the error was raised, so it changes when that code changes.

```text expected-result
the SSH agent at \\.\pipe\openssh-ssh-agent holds no keys: load yours with ssh-add [crates\client\src\sign_in\with_logins.rs:41:24]
```

> [!TEARDOWN]
>
> [07. Empty Agent](../common/teardown/07-empty-agent.md)

> [!NEXT]
>
> [3. Name Keys The Remote Refuses](03-name-keys-the-remote-refuses.md)
