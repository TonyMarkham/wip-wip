# Manual Testing

> [!PURPOSE]
>
> These tests check the wip-wip client and server by hand, because each one starts or stops processes, changes the SSH agent, `~/.ssh/known_hosts` or Git Credential Manager's saved login, or signs in to GitHub.

## Platforms

Windows.

## Before You Start

Run [00. Before You Start](00-before-you-start/00-before-you-start.md) once, before the first test.

It lists what every test needs, warns what the tests change, and gets the machine into the state every test starts from.

## Features

| Feature | What its tests cover | Platforms |
| --- | --- | --- |
| [01. Server](01-server/README.md) | The client starting one server per user, reusing it and replacing a killed one, and the server outliving its console, refusing a client it does not share rights with, and stopping work whose client went away. | All |
| [02. Branches](02-branches/README.md) | Listing a repository's branches from a local path, over HTTPS and over SSH, and refusing an SSH host that is not in `~/.ssh/known_hosts`. | All |
| [03. SSH Agent](03-ssh-agent/README.md) | The message the client prints for a stopped agent, an empty agent, and keys the remote refuses. | All |
| [04. HTTPS Sign-In](04-https-sign-in/README.md) | Signing in to a private repository with the saved login, asking for a login when none is saved, asking again after a refused one, giving up after three, refusing to ask without a terminal, and asking during a fetch. | All |
| [05. Fetch](05-fetch/README.md) | What a fetch prints when nothing changed, when a branch moved or was added, after a branch was deleted, from a relative path, and over SSH. | All |

> [!NEXT]
>
> [00. Before You Start](00-before-you-start/00-before-you-start.md)
