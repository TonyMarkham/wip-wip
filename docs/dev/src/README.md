# Developing On Windows

> [!PURPOSE]
>
> Take a Windows machine from nothing to the client running against a WSL
> distro, and keep it working as you change the code.

## The two programs

`wip-wip`
: A command-line client that runs on Windows. `wip-wip wsl <distro>` installs
  the server in a WSL distro, starts it if needed, and prints its health.

`wip-wip-server`
: A small server that runs in the distro and answers `GET /health` on a Unix
  socket.

Both are built on Windows with Rust. The server is built as a Linux program,
which needs one extra Rust component, but no Linux machine or toolchain.

## How they fit together

The client never runs `wsl.exe` to reach the distro. It logs in over SSH to
`127.0.0.1` on Windows, on a port that WSL forwards to the distro's sshd, and
does everything through that connection:

1. It asks the server in the distro for its health.
2. If no server answers, or the one that answers has a different version from
   the client, it stops that server, copies `wip-wip-server` from your build
   into the distro, and starts it.
3. It prints the server's health.

The version is the package version plus the commit's short hash, such as
`0.1.0+534b041`. So the client and the server must be built from the same
commit.

What lives where:

| On Windows | In the distro |
| --- | --- |
| The repo, and the client and server it builds | sshd, listening on `127.0.0.1:2222` |
| The client's SSH key, in your `.ssh` folder | That key's public half, in the user's `authorized_keys` |
| The distro's host key, in your `known_hosts` | The server and its files, in `~/.local/share/wip-wip/` |
| `wip-wip.toml`, with the user, key and port the client uses | |

## How often each part is done

| When | Page |
| --- | --- |
| Once per Windows machine | [Install The Tools](install-tools.md) |
| Once per distro | [Set Up The Distro](setup.md) |
| After every commit, checkout or pull | [Build](build.md) |
| Every working session | [Start The Distro](run/start-the-distro.md) |
| While you work | [Run The Client](run/run-the-client.md) and [Run A Changed Server](run/run-a-changed-server.md) |
| When something fails | [When A Run Fails](run/when-a-run-fails.md) |
| To remove it all from a distro | [Undo The Setup](undo-setup.md) |

You work in PowerShell, at the root of the repo that holds this book. Commands
that run in the distro are in Linux blocks, and each page says where they run.

> [!NEXT]
>
> [Install The Tools](install-tools.md)
