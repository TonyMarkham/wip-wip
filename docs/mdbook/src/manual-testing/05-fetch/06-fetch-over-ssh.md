# 6. Fetch Over SSH

> [!PURPOSE]
>
> A fetch into a clone whose `origin` is `git@github.com:TonyMarkham/wip-wip.git` signs in with the SSH agent's key.

> [!SETUP]
>
> [09. SSH Clone](../common/setup/09-ssh-clone.md)

### 1. Fetch into the clone

> [!WHY]
>
> The clone's `origin` is an SSH address, so the server must sign in with the agent's key, and nothing has changed since the setup cloned it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\wip-wip"
```

```text expected-result
already up to date
```

> [!TEARDOWN]
>
> [11. SSH Clone](../common/teardown/11-ssh-clone.md)

> [!NEXT]
>
> [Manual Testing](../README.md)
