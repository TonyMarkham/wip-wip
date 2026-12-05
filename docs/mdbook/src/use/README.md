# Use

> [!PURPOSE]
>
> List the distros the client can connect to, connect to one, and read what it
> prints.

The client prints its result on stdout, and its log lines, and the proxy's,
on stderr.

{{#include ../common/workspace-root.md}}

> [!IMPORTANT]
>
> Always run the client built in `target\release`, never through `cargo run`.

## Connect

### 1. List the distros

> [!WHY]
>
> Without a distro name, `connect` prints one command line per installed
> distro, using each name exactly as `wsl.exe --list` prints it. The lines
> start with `wip-client`, so this block first puts `target\release` on
> `PATH`, for this window only, so the lines run as they are printed.

```powershell shell-windows
& {
    $env:PATH = "$PWD\target\release;$env:PATH"
    wip-client connect
}
```

> [!NOTE]
>
> You get one line per installed distro, with your distros' names.

```text expected-result
wip-client connect Ubuntu-26.04
wip-client connect Ubuntu-24.04
```

### 2. Connect to a distro

Copy the line [List the distros](#1-list-the-distros) printed for the distro
you want, paste it in the same window, and press Enter. If you are not sure
which one, use the distro
[Check the default distro](../prerequisites/distro/README.md#1-check-the-default-distro)
named when it printed `PASS`.

> [!WARNING]
>
> - If PowerShell says the term `wip-client` is not recognized, this window
>   has not run [List the distros](#1-list-the-distros). Run it, then paste
>   the line again.
> - If the client prints an error, do [Fix an Error](fix-an-error.md).

> [!NOTE]
>
> The version in the last line is the workspace version in `Cargo.toml`.

> [!EXPECTED]
>
> The client checks the name, checks that `uname -m` in the distro is
> `x86_64`, installs the server at
> `~/.local/share/wip-wip/server/<hash>/wip-server` if it is not already
> there, starts the proxy, and calls /health.
>
> On stderr, `INFO` lines from the client: `installing the server` and
> `copying into the distro` the first time a build is installed, or
> `server already installed` after that. When the proxy has to start the
> server, an `INFO` line from the proxy says `starting the server`. Each line
> has a timestamp, and the install lines show the distro and the install
> path.
>
> On stdout, the last line is:

```text expected-result
/health: serving (wip-server 0.1.0)
```

### 3. Connect again

> [!WHY]
>
> The second run shows that the server from the first one is still running
> and is reused.

Paste the same line again, and press Enter.

> [!EXPECTED]
>
> On stderr, `server already installed`, and no `starting the server`. On
> stdout, the same `/health: serving` line.

> [!NEXT]
>
> [Configure](../configure/README.md)
