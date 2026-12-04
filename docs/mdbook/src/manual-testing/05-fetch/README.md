# 05. Fetch

> [!PURPOSE]
>
> These tests check what `client fetch` prints for each kind of change a remote can have, and that it fetches from a relative path and over SSH.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [1. Say When Already Up To Date](01-say-when-already-up-to-date.md) | A fetch with nothing new prints `already up to date`. | All |
| [2. Report A Moved Branch](02-report-a-moved-branch.md) | After a new commit is pushed to `main`, a fetch prints the old commit, the new one and `refs/remotes/origin/main`. | All |
| [3. Report A New Branch](03-report-a-new-branch.md) | After a new branch is pushed, a fetch prints `(none)`, its commit and its remote-tracking ref. | All |
| [4. Leave A Deleted Branch In Place](04-leave-a-deleted-branch-in-place.md) | After a branch is deleted from the remote, a fetch prints `already up to date` and keeps its remote-tracking ref. | All |
| [5. Fetch Using A Relative Path](05-fetch-using-a-relative-path.md) | `client fetch .` from inside a clone fetches that clone. | All |
| [6. Fetch Over SSH](06-fetch-over-ssh.md) | A fetch from an SSH remote signs in with the agent's key. | All |

> [!NEXT]
>
> [1. Say When Already Up To Date](01-say-when-already-up-to-date.md)
