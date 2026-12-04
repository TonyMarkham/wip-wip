# 02. Branches

> [!PURPOSE]
>
> These tests check that `client git` lists a repository's branches from a local path, over HTTPS and over SSH, and refuses an SSH host it cannot verify.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [1. List A Local Repository's Branches](01-list-a-local-repositorys-branches.md) | A bare repository's branches, each with its full commit ID, match what `git for-each-ref` shows. | All |
| [2. List A Public Repository Over HTTPS](02-list-a-public-repository-over-https.md) | A public repository's branches are listed without asking for a login. | All |
| [3. List A Repository Over SSH](03-list-a-repository-over-ssh.md) | The same branches are listed over SSH, signed in with the agent's key. | All |
| [4. Refuse An Unknown SSH Host](04-refuse-an-unknown-ssh-host.md) | With `github.com` missing from `~/.ssh/known_hosts`, the listing fails with `502 Bad Gateway`. | All |

> [!NEXT]
>
> [1. List A Local Repository's Branches](01-list-a-local-repositorys-branches.md)
