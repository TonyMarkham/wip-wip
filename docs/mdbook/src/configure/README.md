# Configure

> [!PURPOSE]
>
> Choose the log level.

There is no config file. The log level is the `RUST_LOG` environment
variable, default `info`.

{{#include ../common/workspace-root.md}}

## Log level

`wip-client`, and `wip-server` in its `proxy` and `serve` modes, each read
`RUST_LOG` when they start, and log at `info` when it is not set. Logs go to
stderr, so stdout keeps only the client's result and, in the distro, the
protocol bytes.

`RUST_LOG` set in PowerShell changes the client's logs only. `wsl.exe` does
not pass Windows environment variables into the distro unless they are listed
in `WSLENV`, and the client does not set `WSLENV`. So the proxy and the server
inside the distro still log at `info`. To see the server's `debug` lines, you
run the server yourself in the distro, in one window, and connect from a
second window.

### 1. Set the client's log level to debug

> [!WHY]
>
> `debug` adds a line for every `wsl.exe` command the client runs or spawns,
> with its full command line. This sets `RUST_LOG` for this window only.

```powershell shell-windows
$env:RUST_LOG = 'debug'
```

```text expected-result
```

### 2. Connect at debug level

In the same window, paste the line you ran in
[Connect to a distro](../use/README.md#2-connect-to-a-distro), and press
Enter.

> [!WARNING]
>
> If PowerShell says the term `wip-client` is not recognized, run
> [List the distros](../use/README.md#1-list-the-distros) in this window,
> then paste the line again.

> [!EXPECTED]
>
> The same result as in [Use](../use/README.md), with extra `DEBUG` lines
> from the client, such as `running` and `spawning` with each `wsl.exe`
> command line. The proxy's lines stay at `info`.

### 3. Set the client's log level back to info

> [!WHY]
>
> Removing `RUST_LOG` brings back the default, `info`.

```powershell shell-windows
$env:RUST_LOG = $null
```

```text expected-result
```

### 4. Open a shell in the distro

> [!WHY]
>
> Run from the workspace root, `wsl.exe` opens the distro's shell in the same
> folder, seen from the distro under `/mnt/`. The next block finds the server
> binary in `target/` from there.

Type `wsl.exe --distribution`, a space, and the distro's name from the line
you ran in [Connect to a distro](../use/README.md#2-connect-to-a-distro),
then press Enter.

> [!EXPECTED]
>
> A Linux shell prompt in the workspace root, under `/mnt/`.

### 5. Run the server at debug level

> [!WHY]
>
> The server started by the proxy logs at `info` to `wip-server.log`, in
> `~/.local/state/wip-wip/server/<hash>/`. This finds the installed folder
> whose `wip-server` matches the one in `target/`,
> stops that server, and runs it again in this window with `RUST_LOG=debug`.
> The next `connect` through the proxy finds this server instead of starting
> one.

> [!WARNING]
>
> If it prints `FAIL: the current build is not installed in this distro`, type
> `exit`, do [Connect to a distro](../use/README.md#2-connect-to-a-distro),
> then start again from
> [Open a shell in the distro](#4-open-a-shell-in-the-distro).

```bash shell-linux
{
  BUILD_DIR=$(for d in ~/.local/share/wip-wip/server/*/; do cmp -s "${d}wip-server" target/x86_64-unknown-linux-musl/release/wip-server && echo "${d%/}"; done)
  if [ -z "$BUILD_DIR" ]; then
    echo 'FAIL: the current build is not installed in this distro; connect first'
  else
    pkill -f "$BUILD_DIR/[w]ip-server serve"
    while pgrep -f "$BUILD_DIR/[w]ip-server serve" > /dev/null; do sleep 0.1; done
    RUST_LOG=debug "$BUILD_DIR/wip-server" serve
  fi
}
```

> [!EXPECTED]
>
> An `INFO` line `removing a stale socket`, then an `INFO` line `listening`
> with the socket path and version. The server keeps running in this window,
> so leave it open.

### 6. Connect from a second window

> [!WHY]
>
> The first window is busy running the server, so the client runs in another
> one.

Open a second PowerShell window, go to the workspace root as in
[Open PowerShell in the workspace root](../build/README.md#1-open-powershell-in-the-workspace-root),
run [List the distros](../use/README.md#1-list-the-distros), then paste the
same line as before and press Enter.

> [!EXPECTED]
>
> This window prints the same result as in [Use](../use/README.md). The first
> window shows `DEBUG` lines for the connection and the /health request.

### 7. Stop the server and leave the distro

In the first window, press <kbd>Ctrl</kbd>+<kbd>C</kbd> to stop the server,
then type `exit` to go back to PowerShell. The next `connect` starts the
server in the background again, at `info`.

> [!NEXT]
>
> [Inspect](../inspect-stop-clean-up/README.md)
