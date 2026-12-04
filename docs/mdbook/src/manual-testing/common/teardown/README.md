# Teardown

> [!PURPOSE]
>
> These docs put the machine back after a test, whether it passed or failed, and each is run from the test's Teardown card after the test's last step.

## Docs

| Doc | What it does | Used by |
| --- | --- | --- |
| [01. Server Teardown](01-server.md) | Stops the server a test started. | [01.1](../../01-server/01-the-client-starts-the-server.md), [01.2](../../01-server/02-later-requests-reuse-the-server.md), [01.3](../../01-server/03-a-second-server-stops-at-once.md), [01.4](../../01-server/04-the-server-outlives-its-console.md), [01.5](../../01-server/05-a-killed-server-is-replaced.md), [02.2](../../02-branches/02-list-a-public-repository-over-https.md), [02.3](../../02-branches/03-list-a-repository-over-ssh.md), [04.1](../../04-https-sign-in/01-use-the-saved-login.md) |
| [02. Elevated Server Teardown](02-elevated-server.md) | Stops a server started as administrator, from an elevated console it then closes. | [01.6](../../01-server/06-an-administrators-server-refuses-you.md) |
| [03. Large Repository Teardown](03-large-repository.md) | Stops the server started by hand, and deletes the large repository. | [01.7](../../01-server/07-a-request-stops-when-its-client-goes-away.md) |
| [04. Local Repos Teardown](04-local-repos.md) | Stops the server and deletes the three repositories. | [02.1](../../02-branches/01-list-a-local-repositorys-branches.md), [05.1](../../05-fetch/01-say-when-already-up-to-date.md), [05.2](../../05-fetch/02-report-a-moved-branch.md), [05.3](../../05-fetch/03-report-a-new-branch.md), [05.4](../../05-fetch/04-leave-a-deleted-branch-in-place.md), [05.5](../../05-fetch/05-fetch-using-a-relative-path.md) |
| [05. Known Hosts Teardown](05-known-hosts.md) | Puts back `~/.ssh/known_hosts` and `~/.ssh/known_hosts.old` as the setup found them. | [02.4](../../02-branches/04-refuse-an-unknown-ssh-host.md) |
| [06. SSH Agent Service Teardown](06-ssh-agent-service.md) | Puts the `ssh-agent` service's startup type and status back as the setup recorded them. | [03.1](../../03-ssh-agent/01-name-a-stopped-agent.md) |
| [07. Empty Agent Teardown](07-empty-agent.md) | Adds `~/.ssh/id_ed25519` back to the SSH agent and compares its keys with the setup's record. | [03.2](../../03-ssh-agent/02-name-an-empty-agent.md) |
| [08. Test Key Teardown](08-test-key.md) | Removes and deletes the test key, adds `~/.ssh/id_ed25519` back, and compares the agent's keys with the setup's record. | [03.3](../../03-ssh-agent/03-name-keys-the-remote-refuses.md) |
| [09. HTTPS Login Teardown](09-https-login.md) | Signs `TonyMarkham` in to Git Credential Manager again and compares the saved logins with the setup's record. | [04.2](../../04-https-sign-in/02-ask-for-a-login-when-none-is-saved.md), [04.3](../../04-https-sign-in/03-ask-again-after-a-refused-login.md), [04.4](../../04-https-sign-in/04-give-up-after-three-refused-logins.md), [04.5](../../04-https-sign-in/05-refuse-to-ask-without-a-terminal.md) |
| [10. HTTPS Clone Teardown](10-https-clone.md) | Signs `TonyMarkham` in again, compares the saved logins with the setup's record, and deletes the clone. | [04.6](../../04-https-sign-in/06-fetch-asks-for-a-login-too.md) |
| [11. SSH Clone Teardown](11-ssh-clone.md) | Stops the server and deletes the clone. | [05.6](../../05-fetch/06-fetch-over-ssh.md) |
