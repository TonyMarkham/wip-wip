# Manual Tests: Server, Branches, Sign-In And Fetch

This plan is the request that `CLAUDE.md`'s "Write project files only when asked" refers to: write the
book and pages it describes. Change no code.

## Book

A new book, created by this run: `docs/mdbook`, with its `book.toml` at `docs/mdbook/book.toml` and
its pages in `docs/mdbook/src/`. Its title is `wip-wip`.

- Create it with every mdbook-base setting, and set up mdbook-steps, mdbook-callouts,
  mdbook-os-shells, mdbook-expected and mdbook-source in it, each following its own `SKILL.md`.
- It is not a runbook book: give it no `runbook/` directory, so `runbook check` does not apply.
- `src/SUMMARY.md` holds the Manual Testing section at the top level and nothing else. Write no
  `chapter_1.md` or other placeholder page.
- Leave `docs/mdbook/adr/` exactly as it is, outside `src/` and out of the book. `CLAUDE.md` links to
  `docs/mdbook/adr/0001-git-crate.md`, and that path must keep working.
- Add the build output to the repository's `.gitignore`: a `# mdBook` comment and `docs/mdbook/book/`
  after the existing entries.

Every path below is relative to `docs/mdbook/src/manual-testing/`, unless it starts with `docs/`,
`crates/` or `.claude/`.

## Platforms

Windows.

The code also supports Linux and macOS. They are left for a later run.

## The build under test

The tests run the debug build: `target\debug\client.exe`, which starts `target\debug\wip-wip-server.exe`
from its own folder.

- Every command runs in an ordinary PowerShell 7 console, not one opened with **Run as administrator**,
  from the repository root, unless a step says otherwise. Steps that need elevation follow "Elevated
  commands" in the conventions.
- Commands call the client as `.\target\debug\client.exe`, written out in full every time. Set no
  alias and no variable that a later page relies on: a console does not last between tests.
- A step that must run the client from another folder first resolves its full path from the
  repository root in the same step.

## The baseline

`00. Before You Start` gets the machine into one state for the whole run: the baseline. Each setup doc
changes the machine from the baseline into what its test needs, and each teardown doc puts it back to
the baseline.

The baseline is:

- no `wip-wip-server` process running;
- the `ssh-agent` service running, holding the key in `~/.ssh/id_ed25519`, whose public key is
  registered on GitHub as an Authentication Key;
- `github.com` in `~/.ssh/known_hosts`;
- Git Credential Manager holding a saved login for `github.com`;
- no folder `$env:TEMP\wip-wip-test`.

The baseline does not require the agent to hold only `~/.ssh/id_ed25519`: its other keys are the
tester's own. But a teardown can only add back a key it has a file for, so the setups that empty the
agent, those of `03.2` and `03.3`, first record `ssh-add -l` and stop, changing nothing, when the agent
holds any key other than `~/.ssh/id_ed25519`. Their message says the test needs an agent holding only
that key, and that removing the others is the tester's choice. Their teardowns compare `ssh-add -l`
against the record.

### Why the server must be stopped first

One server runs per user, and the client talks to whichever one is running, whatever build started it.
A server left over from another build answers the tests instead of the build under test, and while a
debug server runs, Windows locks `target\debug\wip-wip-server.exe`, so `cargo build` fails. Before You
Start stops it before building, and every teardown stops it again.

## Before You Start

`00-before-you-start/00-before-you-start.md`:

- `[!PURPOSE]` lists what every test needs: PowerShell 7, Git for Windows with Git Credential
  Manager, the OpenSSH Client, the Rust toolchain `DEV.md` "Build prerequisites" names, an account
  that can approve an administrator prompt, and for `04. HTTPS Sign-In` a GitHub personal access token
  that can read the private repository below. It warns what the tests change: the `ssh-agent` service,
  the agent's keys, `~/.ssh/known_hosts`, Git Credential Manager's saved login, and files under
  `$env:TEMP\wip-wip-test`. It says what a result with a marching red border means.
- Steps, in this order: stop any running `wip-wip-server`; build with `cargo build --workspace`;
  check the `ssh-agent` service is running and holds `~/.ssh/id_ed25519`; check `github.com` is in
  `~/.ssh/known_hosts` with `ssh-keygen -F github.com`; check `ssh -T git@github.com` authenticates;
  check Git Credential Manager has a saved login with `git credential-manager github list`.
  Each check says what to do when it fails, from `DEV.md`.

## Fixed values

Setup and teardown docs never ask the tester to substitute a value, so these are fixed for the whole
run:

| What | Value |
| --- | --- |
| Folder for everything the tests make | `$env:TEMP\wip-wip-test` |
| Public repository | `https://github.com/TonyMarkham/wip-wip.git`, and over SSH `git@github.com:TonyMarkham/wip-wip.git` |
| Private repository, for `04. HTTPS Sign-In` | `https://github.com/TonyMarkham/Forksmith.git` |
| GitHub account | `TonyMarkham` |
| The tester's SSH key | `~/.ssh/id_ed25519` |
| A key GitHub does not know | `$env:TEMP\wip-wip-test\wip-wip-test`, made by the setup, with no passphrase |
| A large public repository, for the cancellation test | `https://github.com/rust-lang/rust.git` |

Commits a setup or test makes use `git -c user.name=wip-wip-test -c user.email=wip-wip-test@example.invalid`,
so they do not depend on the tester's git identity.

## What the code settles, and what it does not

- The client prints errors on standard error and exits with code 1. Its messages end with the source
  location the error was raised at. That location changes with the code, so describe it in an
  `[!EXPECTED]` callout instead of quoting it.
- The server is started with its standard output and standard error discarded. A test that needs the
  server's log runs `target\debug\wip-wip-server.exe` itself, in a second console, with
  `$env:RUST_LOG = 'info'`.
- Branch lists and commit IDs from GitHub change over time. Describe them in `[!EXPECTED]` callouts,
  naming a branch that will stay, such as `main`.
- `00. Before You Start` takes the place of `cargo build` in every test. No test page builds.

## Features and tests

The list below is the agreed list for step 4 of "Set up the section" in the mdbook-manual-tests skill.
Use these numbers and titles. Do not split, merge, add or drop tests.

### 01. Server

1. **The Client Starts The Server.** With no server running, `client health` prints
   `server: running, pid <n>`, and `Get-Process wip-wip-server` shows that process.
2. **Later Requests Reuse The Server.** A second `client health` prints the same process ID.
3. **A Second Server Stops At Once.** With one server running, `target\debug\wip-wip-server.exe`
   started by hand with `$env:RUST_LOG = 'info'` logs that another server already owns this user's
   socket and exits with code 0. `Get-Process` still shows one server.
4. **The Server Outlives Its Console.** A server started by a client in a second console window keeps
   running after that window is closed. Open that window with **Win+R** and `conhost.exe pwsh`, so it
   is a plain console started by Windows itself, not a tab of a terminal app or a child of the
   tester's console: a terminal that keeps its programs in a job can stop the server breaking away,
   and then the server closes with it. In that window, change to the repository root before running the
   client.
5. **A Killed Server Is Replaced.** After `Stop-Process -Name wip-wip-server -Force`, the next
   `client health` starts a new server with a new process ID: a killed server never leaves its lock
   behind.
6. **An Administrator's Server Refuses You.** A server started from an elevated console refuses an
   ordinary console's client, which says the server refused the connection and starts no second
   server. Its teardown stops the elevated server from an elevated console.
7. **A Request Stops When Its Client Goes Away.** With the server running by hand with
   `$env:RUST_LOG = 'info'`, a `client fetch` from the large public repository into an empty repository
   is stopped with Ctrl+C while it downloads. The server logs that the client went away before the
   blocking work finished, and the next `client health` is answered.

### 02. Branches

1. **List A Local Repository's Branches.** `client git` with the path of the bare repository the setup
   made prints one line per branch, as `<commit> <name>` with the full commit ID, matching
   `git -C <that repository> for-each-ref refs/heads --format='%(objectname) %(refname:short)'`. It
   uses the `local-repos` setup of `05. Fetch`.
2. **List A Public Repository Over HTTPS.** `client git https://github.com/TonyMarkham/wip-wip.git`
   lists its branches without asking for a login.
3. **List A Repository Over SSH.** `client git git@github.com:TonyMarkham/wip-wip.git` lists the same
   branches as test 2, signed in with the agent's key.
4. **Refuse An Unknown SSH Host.** With `github.com` removed from `~/.ssh/known_hosts`, the same
   command fails with `502 Bad Gateway` and the message `DEV.md` "Troubleshooting SSH" names.
   `ssh-keygen -R github.com` writes `~/.ssh/known_hosts.old`, replacing any file already there, so the
   setup first copies both `~/.ssh/known_hosts` and, when it exists, `~/.ssh/known_hosts.old` into
   `$env:TEMP\wip-wip-test`, recording whether `known_hosts.old` existed, then removes the entry. The
   teardown puts both copies back, deletes `~/.ssh/known_hosts.old` only when the setup recorded that
   there was none, checks `ssh-keygen -F github.com` finds the entry, and deletes
   `$env:TEMP\wip-wip-test`.

### 03. SSH Agent

Each test runs `client git git@github.com:TonyMarkham/wip-wip.git` and checks the message the client
prints for one agent problem, from `crates/client/src/sign_in/sign_in_problem.rs`.

1. **Name A Stopped Agent.** With the `ssh-agent` service stopped, the client says no SSH agent answered
   at `\\.\pipe\openssh-ssh-agent`. Stopping and starting the service are elevated. The setup records
   the service's status and startup type first, and the teardown puts both back.
2. **Name An Empty Agent.** With every key removed from the agent by `ssh-add -D`, the client says the
   agent holds no keys. The teardown adds `~/.ssh/id_ed25519` back, and compares `ssh-add -l` against
   the setup's record.
3. **Name Keys The Remote Refuses.** With the agent holding only the key the setup made at
   `$env:TEMP\wip-wip-test\wip-wip-test`, the client says the remote refused every key in the agent.
   The teardown removes that key from the agent, deletes its files, adds `~/.ssh/id_ed25519` back, and
   compares `ssh-add -l` against the setup's record.

### 04. HTTPS Sign-In

Every test here uses the private repository. Tests 2 to 6 need Git Credential Manager to have no saved
login, so their setups record `git credential-manager github list`, then run
`git credential-manager github logout TonyMarkham`, as `DEV.md` "HTTPS setup" describes. Their
teardowns sign in again by running `git ls-remote --heads` against the private repository, which opens
Git Credential Manager's sign-in, and compare `git credential-manager github list` against the record.

There are two setup docs, each with its own teardown:

- **`https-login`**, for tests 2 to 5: records, then logs out.
- **`https-clone`**, for test 6: first clones the private repository over HTTPS into
  `$env:TEMP\wip-wip-test\forksmith`, while the saved login still works, then records and logs out as
  `https-login` does. Its teardown also deletes `$env:TEMP\wip-wip-test`.

1. **Use The Saved Login.** `client git` against the private repository lists its branches without
   asking for anything.
2. **Ask For A Login When None Is Saved.** The client says the repository needs a login and the
   credential helper has none saved, asks for a user name, then a password or token without showing
   what is typed. With `TonyMarkham` and the personal access token, it lists the branches.
3. **Ask Again After A Refused Login.** A wrong token first: the client says the repository refused
   that login and asks again. The right token second: it lists the branches.
4. **Give Up After Three Refused Logins.** Three wrong tokens: the client stops after the third and
   says the login was refused after 3 logins.
5. **Refuse To Ask Without A Terminal.** With standard input piped, such as `'' | .\target\debug\client.exe git <url>`,
   the client asks nothing and says standard input is not a terminal to ask on.
6. **Fetch Asks For A Login Too.** `client fetch` into the clone `https-clone` made asks for a login
   the same way, and with the right token prints `already up to date`, since nothing has changed since
   the clone.

### 05. Fetch

Tests 1 to 5 use local repositories that one setup doc, the `local-repos` theme, makes under
`$env:TEMP\wip-wip-test`: a bare repository with one commit on `main`, a clone of it to fetch into, and
a second clone to make changes in and push from. Its teardown stops the server and deletes
`$env:TEMP\wip-wip-test`.

1. **Say When Already Up To Date.** A fetch with nothing new prints `already up to date`.
2. **Report A Moved Branch.** After a new commit is pushed to `main` from the second clone, a fetch
   prints one line: the old commit, the new commit, and `refs/remotes/origin/main`. The old and new
   commits are the ones `git rev-parse` shows before and after.
3. **Report A New Branch.** After a new branch is pushed, a fetch prints `(none)` for the old side, its
   commit, and `refs/remotes/origin/<branch>`.
4. **Leave A Deleted Branch In Place.** After a branch is deleted from the bare repository, a fetch
   prints `already up to date`, and `git -C <clone> branch -r` still lists it: fetch does not prune.
5. **Fetch Using A Relative Path.** Run from inside the clone, `client fetch .` fetches that clone,
   though the server's working folder is not the client's.
6. **Fetch Over SSH.** Into a clone of `git@github.com:TonyMarkham/wip-wip.git` the setup makes, a fetch
   signs in with the agent's key and prints `already up to date`.

## Not in this run

- Linux and macOS.
- Another user's client reaching your server.
- An agent that answers with something other than a list of keys.
- `client git` refusing an `http://` URL or a URL with a password: automated tests cover the URL rules.
