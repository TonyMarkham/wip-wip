# Setup

> [!PURPOSE]
>
> These docs prepare the machine for a test, and each is run from the test's Setup card before the test's first step.

## Docs

| Doc | What it does | Used by |
| --- | --- | --- |
| [01. Large Repository Setup](01-large-repository.md) | Makes an empty repository whose `origin` is `rust-lang/rust`, for a fetch that takes long enough to stop part-way. | [01.7](../../01-server/07-a-request-stops-when-its-client-goes-away.md) |
| [02. Local Repos Setup](02-local-repos.md) | Makes a bare repository with one commit on `main`, a clone to fetch into, and a second clone to push from. | [02.1](../../02-branches/01-list-a-local-repositorys-branches.md), [05.1](../../05-fetch/01-say-when-already-up-to-date.md), [05.2](../../05-fetch/02-report-a-moved-branch.md), [05.3](../../05-fetch/03-report-a-new-branch.md), [05.4](../../05-fetch/04-leave-a-deleted-branch-in-place.md), [05.5](../../05-fetch/05-fetch-using-a-relative-path.md) |
| [03. Known Hosts Setup](03-known-hosts.md) | Removes `github.com` from `~/.ssh/known_hosts`, after keeping copies to put back. | [02.4](../../02-branches/04-refuse-an-unknown-ssh-host.md) |
| [04. SSH Agent Service Setup](04-ssh-agent-service.md) | Records the `ssh-agent` service's status and startup type, then stops it. | [03.1](../../03-ssh-agent/01-name-a-stopped-agent.md) |
| [05. Empty Agent Setup](05-empty-agent.md) | Records the SSH agent's keys, then removes every key from it. | [03.2](../../03-ssh-agent/02-name-an-empty-agent.md) |
| [06. Test Key Setup](06-test-key.md) | Records the SSH agent's keys, then leaves it holding only a new key GitHub does not know. | [03.3](../../03-ssh-agent/03-name-keys-the-remote-refuses.md) |
| [07. HTTPS Login Setup](07-https-login.md) | Records the GitHub logins Git Credential Manager has saved, then signs `TonyMarkham` out. | [04.2](../../04-https-sign-in/02-ask-for-a-login-when-none-is-saved.md), [04.3](../../04-https-sign-in/03-ask-again-after-a-refused-login.md), [04.4](../../04-https-sign-in/04-give-up-after-three-refused-logins.md), [04.5](../../04-https-sign-in/05-refuse-to-ask-without-a-terminal.md) |
| [08. HTTPS Clone Setup](08-https-clone.md) | Clones the private repository over HTTPS, then records the saved GitHub logins and signs `TonyMarkham` out. | [04.6](../../04-https-sign-in/06-fetch-asks-for-a-login-too.md) |
| [09. SSH Clone Setup](09-ssh-clone.md) | Clones `git@github.com:TonyMarkham/wip-wip.git` over SSH. | [05.6](../../05-fetch/06-fetch-over-ssh.md) |
