# 1. Name A Stopped Agent

> [!PURPOSE]
>
> With the `ssh-agent` service stopped, the client says no SSH agent answered at `\\.\pipe\openssh-ssh-agent`.

> [!SETUP]
>
> [04. SSH Agent Service](../common/setup/04-ssh-agent-service.md)

### 1. List the repository's branches over SSH

> [!WHY]
>
> The server signs in over SSH only through the agent, so with no agent it cannot sign in, and the client must say why.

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
no SSH agent answered at \\.\pipe\openssh-ssh-agent: start one and load your key with ssh-add, then stop wip-wip-server so the next request starts one that sees it [crates\client\src\sign_in\with_logins.rs:41:24]
```

> [!TEARDOWN]
>
> [06. SSH Agent Service](../common/teardown/06-ssh-agent-service.md)

> [!NEXT]
>
> [2. Name An Empty Agent](02-name-an-empty-agent.md)
