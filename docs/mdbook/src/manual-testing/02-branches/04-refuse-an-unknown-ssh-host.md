# 4. Refuse An Unknown SSH Host

> [!PURPOSE]
>
> With `github.com` missing from `~/.ssh/known_hosts`, `client git` over SSH fails with `502 Bad Gateway` because the host key is unknown.

> [!SETUP]
>
> [03. Known Hosts](../common/setup/03-known-hosts.md)

### 1. List the repository's branches over SSH

> [!WHY]
>
> The server checks GitHub's host key against `~/.ssh/known_hosts`, and must refuse a host it cannot find there.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe git git@github.com:TonyMarkham/wip-wip.git
```

> [!NOTE]
>
> The parts in square brackets are where in the source the error was raised, first in `git-ops` and then in the client, so they change when that code changes.

```text expected-result
server answered 502 Bad Gateway to /get-branches: failed to connect to git@github.com:TonyMarkham/wip-wip.git: invalid or unknown remote ssh hostkey (class Ssh, code Certificate) [crates\git-ops\src\ops\remote_branches.rs:59:28] [crates\client\src\server_connection.rs:158:17]
```

> [!TEARDOWN]
>
> [05. Known Hosts](../common/teardown/05-known-hosts.md)

> [!NEXT]
>
> [03. SSH Agent](../03-ssh-agent/README.md)
