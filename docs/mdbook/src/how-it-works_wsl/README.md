# How the Client and Server Work over WSL

> [!PURPOSE]
>
> Explain how `wip-client` on Windows reaches `wip-server` in a WSL distro,
> from listing the distros to closing the connection.

The client never opens a network port. Every command it runs in the distro
goes through `wsl.exe`, and it talks to the server only through the stdin and
stdout of one `wsl.exe` child process. Inside the distro, one `wip-server`
binary runs as two processes: `proxy`, which `wsl.exe` starts for each
connection, and `serve`, the server itself, which keeps running.

```text
wip-client           Windows. Writes requests to, and reads responses from, its wsl.exe child.
   |  stdin and stdout pipes
wsl.exe              Windows. Runs `wip-server proxy` in the distro, with the same stdin and stdout.
   |  stdin and stdout
wip-server proxy     Distro. Copies bytes between its stdin and stdout and the server's socket.
   |  ~/.wip/server/<hash>/wip-server.sock
wip-server serve     Distro. Answers requests, and keeps running after the client exits.
```

## A connection, in order

These are the steps `wip-client connect <distro>` goes through. Steps 1 to 5
run in the client, 6 and 7 in the distro, and 8 to 10 across the whole chain.

### 1. The client lists the distros

The client runs `wsl.exe --list --quiet`, which prints one distro name per
line. `wsl.exe` writes its own output in UTF-16LE, so the client decodes it
as UTF-16LE, drops a byte order mark if there is one, trims each line and
skips blank ones. Each name must be non-empty and have no leading or trailing
whitespace and no control characters.

> [!WHY]
>
> `wsl.exe` writes UTF-8 instead when the `WSL_UTF8` environment variable is
> set. The client removes `WSL_UTF8` from the environment of every `wsl.exe`
> it starts, so the output of `--list` is always UTF-16LE.

Without a distro name, the client prints one `wip-client connect <name>` line
per distro and stops there. With a name, the name must match a listed one
exactly, including its case; otherwise the client stops with
`[UnknownDistro Error]`, listing the installed distros. `wsl.exe --list` fails
when no distro is installed, and the client then stops with
`[Transport Error]`.

### 2. The client checks the distro's architecture

Every command the client runs in the distro, from here on, has this form:

```text
wsl.exe --distribution <name> --cd ~ --exec <program> <arguments>
```

| Part | What it does |
| --- | --- |
| `--distribution <name>` | Runs the command in that distro. |
| `--cd ~` | Starts the command in the user's home folder. `wsl.exe` expands `~` itself, so every relative path the client passes is relative to the home folder. |
| `--exec <program> <arguments>` | Runs the program directly, without a shell, so the arguments reach it unchanged. |

The first such command is `uname -m`. Linux programs write UTF-8, so the
client reads its stdout as UTF-8 and trims it. Unless it is `x86_64`, the
client stops with `[UnsupportedArch Error]`.

> [!WHY]
>
> The server is built only for `x86_64-unknown-linux-musl`. musl links it
> statically, so it runs in any `x86_64` distro, whatever its C library.

### 3. The client finds the server build

The client reads `target\x86_64-unknown-linux-musl\release\wip-server` in the
workspace it was built in. It finds the workspace from the path of its own
crate, recorded at build time, not from the current folder. If the file is
missing, the client stops with `[ServerBinary Error]`.

The client hashes the file's bytes with Rust's `DefaultHasher`, and writes the
64-bit hash as 16 hex digits. That names the build's folder in the distro:

```text
~/.wip/server/<16 hex digits>/wip-server
```

It then runs `test -x .wip/server/<hash>/wip-server` in the distro. Exit code
0 means the build is installed, and the client logs
`server already installed`. Exit code 1 means it is not. Any other exit code
is an error.

> [!WHY]
>
> Naming the folder after the hash means a rebuilt server is installed into a
> new folder, with its own socket and its own server process, so a new build
> never talks to a server started from an old one. An unchanged build is not
> copied again.

> [!NOTE]
>
> If a Rust release changes `DefaultHasher`, the same build gets a new folder
> name and is installed once more. The old folder stays until you remove it,
> as on [Remove Old Builds](../inspect-stop-clean-up/remove-old-builds.md).

### 4. The client installs the server, if needed

When the build is not installed, the client logs `installing the server` and
copies it in. The copy does not pass through the client's pipes: the distro
reads the file from Windows, through its Windows drive mount.

1. The client turns the binary's path into a full Windows path, removes the
   `\\?\` prefix Windows puts on it, and changes `\` to `/`.
2. It runs `wslpath -u <path>` in the distro, which prints the same file's
   path inside the distro. The client logs `copying into the distro` with
   both paths.
3. It runs `sh -c <script> wip-install <source> <destination>` in the distro,
   with this script:

```text
set -e; mkdir -p "$(dirname "$2")"; cp -f "$1" "$2.tmp"; chmod 755 "$2.tmp"; mv -f "$2.tmp" "$2"
```

> [!WHY]
>
> The file is copied under a temporary name, made executable, and only then
> renamed to `wip-server`. So `wip-server` never exists half written, and the
> `test -x` of a later connect never finds a partial copy. The paths are
> passed as the script's arguments, `$1` and `$2`, not written into the
> script, so a path with spaces stays in one piece. `wip-install` is the
> script's `$0`, the name its error messages show.

### 5. The client starts the proxy

The client starts this command, and does not wait for it to finish:

```text
wsl.exe --distribution <name> --cd ~ --exec .wip/server/<hash>/wip-server proxy
```

Its stdin and stdout are pipes to the client, and its stderr is the client's
own stderr. WSL connects them to the stdin, stdout and stderr of
`wip-server proxy` in the distro. From here on, the client's whole channel to
the server is those two pipes: what it writes to the stdin pipe reaches the
proxy's stdin, and what the proxy writes to its stdout comes back on the
stdout pipe.

> [!NOTE]
>
> Because the proxy's stderr is the client's stderr, the proxy's log lines,
> such as `starting the server`, and its errors, such as `[Startup Error]`,
> appear in the client's window.

### 6. The proxy connects to the server, or starts it

The proxy finds its paths from the location of its own binary. The socket,
`wip-server.sock`, and the log, `wip-server.log`, sit next to it, in the
build's folder.

The proxy connects to the socket. If no server is listening, it starts one:

1. It opens `wip-server.log`, creating it if needed, to append to it.
2. It logs `starting the server`, and starts `wip-server serve` from the same
   folder, with stdin and stdout connected to nothing, stderr appended to
   `wip-server.log`, and in a process group of its own.
3. It tries to connect again every 50 ms. If the server exits first, the proxy
   stops with `[Startup Error]`, naming the log. If 5 seconds pass without a
   connection, it stops with `[Startup Error]` too.

> [!WHY]
>
> The server is detached from the proxy, so it keeps running after the proxy
> and the client exit, and the next connect reuses it. Its stdout goes
> nowhere, so nothing it prints can get into the bytes the proxy relays.

### 7. The server accepts the connection

When `serve` starts, it checks for a socket file. If there is one and a
server answers on it, `serve` stops with `[Startup Error]`, since another
server already owns the folder. If no server answers, the file was left
behind by a server that has stopped: `serve` logs `removing a stale socket`
and deletes it.

It then listens on the socket, logs `listening` with the socket path and its
version, and accepts connections for as long as it runs. Each connection is
served on a thread of its own, so several clients can be connected at once,
each through its own proxy.

### 8. The client sends /health

The client builds one request, an `Envelope` with id `1` and a
`HealthRequest` payload, writes it to the proxy's stdin as one frame, and
flushes it. [Frames](#frames) describes the bytes.

The proxy copies bytes without reading them. One thread copies its stdin to
the socket, and the main thread copies the socket to its stdout, 16 KiB at a
time.

> [!WHY]
>
> The proxy flushes stdout after every chunk it writes. Its stdout is line
> buffered and the frames are binary, so without the flush a response could
> wait in the buffer for a newline that never comes.

### 9. The server answers

The server reads the frame and checks its id. An id of `0` is never valid, so
the server logs a warning and does not answer. For a `HealthRequest`, it
answers with an `Envelope` that carries the same id and a `HealthResponse`:
status `SERVING`, and its version, which is the workspace version in
`Cargo.toml`. An envelope with a `HealthResponse` or with no payload gets a
warning and no answer.

The server then waits for the next frame on the same connection.

### 10. The connection closes

The client reads one frame from the proxy's stdout. If the stream ends first,
it stops with `[Protocol Error]`, because the server closed the connection
without answering. Otherwise it closes down the chain:

1. The client closes the proxy's stdin, and waits for `wsl.exe` to exit.
2. The proxy's stdin thread reads the end of stdin, and shuts down the
   socket's write half.
3. The server reads the end of the stream between two frames, and closes its
   side of the connection.
4. The proxy's main thread reads the end of the socket, and the proxy exits.
5. `wsl.exe` exits with the proxy's exit code. Unless it is a success, the
   client stops with `[Transport Error]`.

> [!WHY]
>
> The proxy shuts down only the socket's write half, so the server sees the
> end of the requests but can still send everything it has left. The socket
> closes only once the server has finished.

Last, the client checks that the response carries id `1`, a `HealthResponse`
and a status it knows, and prints the result on stdout:

```text
/health: serving (wip-server 0.1.0)
```

The server keeps running, and the next connect to the same build reuses it.

## Frames

Every message, in both directions, is an `Envelope`, sent as one frame:

| Bytes | What they hold |
| --- | --- |
| The first 4 | The length of the rest, as an unsigned 32-bit little-endian integer. |
| The rest | The `Envelope`, encoded as protobuf. |

A frame's length is at most 16 MiB. A longer length is rejected before any
memory is set aside for it. A stream that ends between two frames has ended
cleanly; one that ends inside a frame is an error.

The messages are defined in `crates/wip-proto/proto/wip/v1/`, and compiled
into Rust at build time with protox and prost.

| Message | Field | Type | What it holds |
| --- | --- | --- | --- |
| `Envelope` | `id` | `uint64` | The request's id. A response carries the id of the request it answers. `0` is never valid, because it is what an unset field reads as. |
| `Envelope` | `payload` | one of `health_request`, `health_response` | What the envelope carries. |
| `HealthRequest` | | | No fields. Asks the server for its health. |
| `HealthResponse` | `status` | `HealthStatus` | `HEALTH_STATUS_SERVING` when the server is serving; `HEALTH_STATUS_UNSPECIFIED` when it was not set. |
| `HealthResponse` | `server_version` | `string` | The version of the server binary that answered. |

## Where the output goes

The protocol shares the proxy's stdout with nothing else, so every log line
goes to stderr:

| Process | stdout | stderr |
| --- | --- | --- |
| `wip-client` | The result: the `/health` line, or one `connect` line per distro. | Its log lines and errors. |
| `wip-server proxy` | Only the server's bytes. | Its log lines and errors, shown in the client's window. |
| `wip-server serve` | Nothing. | Its log lines and errors, appended to `wip-server.log` in the build's folder. |

Each process logs at the level in `RUST_LOG`, or at `info` when it is not set.
`RUST_LOG` set on Windows reaches only the client, because `wsl.exe` passes no
Windows environment variable into the distro unless it is listed in `WSLENV`.
[Configure](../configure/README.md) shows how to see the server's `debug`
lines.

## The wsl.exe commands of one connect

`…` stands for `wsl.exe --distribution <name> --cd ~`.

| Command | Runs |
| --- | --- |
| `wsl.exe --list --quiet` | On every connect. |
| `… --exec uname -m` | On every connect. |
| `… --exec test -x .wip/server/<hash>/wip-server` | On every connect. |
| `… --exec wslpath -u <path>` | Only when the build is not installed. |
| `… --exec sh -c <script> wip-install <source> <destination>` | Only when the build is not installed. |
| `… --exec .wip/server/<hash>/wip-server proxy` | On every connect, and kept running until the client closes its stdin. |

With `RUST_LOG` set to `debug`, the client logs each of these with its full
command line: `running` for the ones it waits for, and `spawning` for the
proxy.
