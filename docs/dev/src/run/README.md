# Run

> [!PURPOSE]
>
> Run the client against the distro, and keep it working as you change the
> code.

> [!SETUP]
>
> [Set Up The Distro](../setup.md), once for the distro, and
> [Build](../build.md), from the current commit.

The client logs in to the distro over SSH, with the user, key and port in
`wip-wip.toml`. If the server there is running and has the client's version,
it leaves it alone. Otherwise it stops it, copies the server from
[Build](../build.md) into the distro, and starts it. Then it prints the
server's health.

The server's version is the package version plus the commit hash, so the
client replaces the server only when the commit changes. That is why a changed
server has its own page.

The server keeps its files in `~/.local/share/wip-wip/` in the distro:

| File | What it is |
| --- | --- |
| `wip-wip-server` | The server, copied in by the client. |
| `server.sock` | The Unix socket the server listens on. |
| `server.pid` | The running server's process id. |
| `server.log` | The server's log, added to on every start. |

The pages in this section:

[Start The Distro](start-the-distro.md)
: The client doesn't start the distro, so it must be running first. Both run
  pages begin here.

[Run The Client](run-the-client.md)
: Run it, and check its health line.

[Run A Changed Server](run-a-changed-server.md)
: Get a changed server into the distro, committed or not.

[When A Run Fails](when-a-run-fails.md)
: What each error the client prints means, and the step that fixes it.

> [!NEXT]
>
> [Start The Distro](start-the-distro.md)
