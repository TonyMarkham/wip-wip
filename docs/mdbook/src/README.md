# Introduction

This book takes you from a Windows machine that may have none of the
prerequisites to a working connection between the POC client and its server in
a WSL distro.

## What the POC is

A Windows client that installs a server into a WSL distro and talks to it only
through the stdin and stdout of a `wsl.exe` child process. No TCP port is
opened.

| Crate | What it is |
| --- | --- |
| `wip-client` | The Windows CLI. Its one subcommand is `connect [DISTRO]`. |
| `wip-server` | The Linux binary installed into the distro. `serve` runs the server on a Unix socket. `proxy` relays stdio to that socket, and starts `serve` first if it is not running. |
| `wip-proxy` | The library behind `proxy`. It copies raw bytes without interpreting them. |
| `wip-transport` | Everything that goes through `wsl.exe`. |
| `wip-proto` | The protobuf messages, built with prost and protox, and the framing: a 4-byte little-endian length, then the encoded `Envelope`. |

## How a connection works

`wip-client connect <distro>`:

1. Checks the name against the distros `wsl.exe --list --quiet` prints. The
   match is exact and case-sensitive.
2. Runs `uname -m` in the distro and stops unless it prints `x86_64`.
3. Reads `target\x86_64-unknown-linux-musl\release\wip-server` from the
   workspace and hashes it. The build is installed at
   `~/.local/share/wip-wip/server/<hash>/wip-server` in the distro, unless it
   is already there.
4. Starts `wip-server proxy` in the distro through `wsl.exe`. If no server is
   listening on `$XDG_RUNTIME_DIR/wip-wip/server/<hash>/wip-server.sock`, the
   proxy starts `wip-server serve` in the background and waits up to 5 seconds
   for it. The server logs to
   `~/.local/state/wip-wip/server/<hash>/wip-server.log`.
5. Sends one /health request through the proxy's stdin, reads the answer from
   its stdout, closes the proxy and prints the result.

The server keeps running after the client exits.

## The journey

Work through the chapters in order, following the **Next** card at the end of
each page. You have a working connection at the end of [Use](use/README.md).

| Chapter | What you do | When |
| --- | --- | --- |
| [Prerequisites](prerequisites/README.md) | Check each prerequisite, and install the ones that fail. | Always. Each check takes seconds. |
| [Build](build/README.md) | Open PowerShell in the workspace root, and build the client and the server. | Once. |
| [Use](use/README.md) | List the distros and connect. | Whenever you want to connect. |
| [Configure](configure/README.md) | Choose the log level. | Only if you want to. |
| [Inspect](inspect-stop-clean-up/README.md) | Read the server's log. | When you need to. |

After the chapters, the sidebar has three more parts. You never read them in
order:

- **Tasks:** rebuild after changing the code, stop servers, and remove
  builds. Do one when you need it.
- **Fixes:** each one fixes a check that printed `FAIL`. You reach one only
  from that check.
- **Shared Steps:** opening and leaving a shell in the distro. The pages that
  need them link them.

## How the pages work

- **Windows commands run in PowerShell.** Open it from the Start menu: type
  `PowerShell` and open it. The blocks work in Windows PowerShell and in
  PowerShell 7. Commands inside the distro are Linux shell commands.
- **The workspace root is the folder that holds `docs` and `Cargo.toml`.**
  This book is in its `docs\mdbook` folder. The prerequisite checks run in any
  folder. From [Build](build/README.md) on, every command runs from the workspace
  root, and the client and server run from `target` inside it.
- **Paste a whole block, then press Enter once.** Every multi-line block is a
  single statement: PowerShell blocks are wrapped in `& { … }`, which runs the
  lines inside as one script block, and Linux blocks in `{ … }`. So nothing
  runs until that Enter, and then all of it runs.
- **Every block stands on its own.** No block uses a variable set by another
  block, so you can open a new window at any point and carry on, from the
  workspace root.
- **You connect by running a line the client prints.**
  [List the distros](use/README.md#1-list-the-distros) prints one line per installed
  distro, and you paste the line for the one you want. In a new window, run
  List the distros first.
- **Checks print `PASS:` or `FAIL:`.** On `PASS`, go to the **Next** card. On
  `FAIL`, the warning before the check links the page that fixes it: do that
  page's steps, and its last step runs the check again.
- **Each page has one sequence of steps, numbered from 1.**

> [!NOTE]
>
> An expected result with a red dashed border was worked out from the source
> code, not captured from a run. Its header says so.

> [!NEXT]
>
> [Prerequisites](prerequisites/README.md)
