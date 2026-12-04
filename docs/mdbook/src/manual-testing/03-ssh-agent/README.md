# 03. SSH Agent

> [!PURPOSE]
>
> These tests check that, when an SSH sign-in fails because of the SSH agent, `client git git@github.com:TonyMarkham/wip-wip.git` says which agent problem it is.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [1. Name A Stopped Agent](01-name-a-stopped-agent.md) | With the `ssh-agent` service stopped, the client says no SSH agent answered at `\\.\pipe\openssh-ssh-agent`. | All |
| [2. Name An Empty Agent](02-name-an-empty-agent.md) | With every key removed from the agent, the client says the agent holds no keys. | All |
| [3. Name Keys The Remote Refuses](03-name-keys-the-remote-refuses.md) | With only a key GitHub does not know in the agent, the client says the remote refused every key in the agent. | All |

> [!NEXT]
>
> [1. Name A Stopped Agent](01-name-a-stopped-agent.md)
