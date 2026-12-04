# 3. Name Keys The Remote Refuses

> [!PURPOSE]
>
> With the SSH agent holding only a key GitHub does not know, the client says the remote refused every key in the agent.

> [!SETUP]
>
> [06. Test Key](../common/setup/06-test-key.md)

### 1. List the repository's branches over SSH

> [!WHY]
>
> The agent offers a key, but GitHub refuses it, and the client must say so.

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
git@github.com:TonyMarkham/wip-wip.git refused every key in the SSH agent at \\.\pipe\openssh-ssh-agent: register your public key with the remote, for GitHub with gh ssh-key add [crates\client\src\sign_in\with_logins.rs:41:24]
```

> [!TEARDOWN]
>
> [08. Test Key](../common/teardown/08-test-key.md)

> [!NEXT]
>
> [04. HTTPS Sign-In](../04-https-sign-in/README.md)
