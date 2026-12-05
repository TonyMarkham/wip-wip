# How the Client and Server Work over WSL

> [!PURPOSE]
>
> Explain, in plain words, what happens when `wip-client` on Windows connects
> to `wip-server` inside a Linux distro in WSL, from the moment you run it to
> the moment it finishes.

WSL lets Windows run Linux. Each Linux system installed in it is called a
distro. This project has two programs:

- `wip-client` runs on Windows. It is the one you start.
- `wip-server` runs inside the distro. The client puts it there and talks to
  it.

The two never talk over the network. Windows comes with a program called
`wsl.exe`, which runs a command inside a distro and carries text both ways:
what Windows sends in goes to the command, and what the command prints comes
back to Windows. The client does everything through `wsl.exe` in this way.

Inside the distro, the one `wip-server` program does two jobs, as two copies
running separately:

- the **server**, `wip-server serve`, which answers the client and keeps
  running after the client has finished, ready for next time; and
- the **go-between**, `wip-server proxy`, which is started fresh for each
  connection and only passes messages between the client and the server,
  without reading them.

The whole chain looks like this:

```text
wip-client           On Windows. The program you run.
   |
wsl.exe              On Windows. Carries messages into and out of the distro.
   |
wip-server proxy     In the distro. Passes messages to and from the server.
   |  $XDG_RUNTIME_DIR/wip-wip/server/<code>/wip-server.sock
wip-server serve     In the distro. Answers, and stays running afterwards.
```

## A connection, in order

This is what happens when you run `wip-client connect <distro>`. Steps 1 to 5
happen on Windows, steps 6 and 7 in the distro, and steps 8 to 10 along the
whole chain.

### 1. The client lists the distros

The client asks `wsl.exe` for the names of the installed distros, with
`wsl.exe --list --quiet`, which prints one name per line.

`wsl.exe` writes this list in a different text format (UTF-16LE) from the one
Linux programs use (UTF-8). The client reads it in that format and tidies each
name: it drops an invisible marker that can start the text, trims spaces from
both ends, and skips blank lines. A name must not be empty, must not start or
end with a space, and must not contain invisible control characters such as
tabs.

> [!WHY]
>
> When an environment setting called `WSL_UTF8` is turned on, `wsl.exe`
> switches to the Linux text format instead. The client turns that setting off
> for every `wsl.exe` it starts, so the list always comes back in the same
> format and reads correctly.

If you leave out the distro name, the client prints one ready-made
`wip-client connect <name>` line for each distro and stops there. If you give
a name, it must match a listed one exactly, capital letters included.
Otherwise the client stops with `[UnknownDistro Error]` and lists the distros
you do have. If no distro is installed at all, `wsl.exe --list` fails, and the
client stops with `[Transport Error]`.

### 2. The client checks the distro's processor type

From here on, every command the client runs in the distro goes through
`wsl.exe` in the same way:

```text
wsl.exe --distribution <name> --cd ~ --exec <program> <arguments>
```

| Part | What it means |
| --- | --- |
| `--distribution <name>` | Run the command in this distro. |
| `--cd ~` | Start in your home folder in the distro. So every file location the client gives is counted from that home folder. |
| `--exec <program> <arguments>` | Run the program directly, with exactly the words given. Nothing in between can change those words before they reach it. |

The first such command, `uname -m`, asks the distro what type of processor it
runs on. The client reads the answer as ordinary Linux text. Unless the answer
is `x86_64`, meaning a 64-bit Intel or AMD processor, the client stops with
`[UnsupportedArch Error]`.

> [!WHY]
>
> The server is built only for `x86_64` processors, as
> `x86_64-unknown-linux-musl`. musl builds it with everything it needs packed
> inside it, so it runs in any `x86_64` distro, whatever basic system
> libraries that distro has.

### 3. The client finds the server it built

The client looks for the server program you built, at
`target\x86_64-unknown-linux-musl\release\wip-server` in the project folder.
It finds the project folder from where the client itself was built, not from
the folder you run it in. If the file is not there, the client stops with
`[ServerBinary Error]`.

The client then works out a fingerprint of the file: a 16-character code,
made of digits and the letters a to f, calculated from the file's contents. It
is a hash, made with Rust's `DefaultHasher`. A changed file gives a different
code. The code names the folder the server goes in, inside the distro:

```text
~/.local/share/wip-wip/server/<16-character code>/wip-server
```

Next, it asks the distro whether a ready-to-run server is already in that
folder, with `test -x .local/share/wip-wip/server/<code>/wip-server`. The
answer comes back as
an exit code, a number a program hands back when it finishes. `0` means yes,
and the client logs `server already installed`. `1` means no. Any other number
is treated as an error.

> [!WHY]
>
> Because the folder is named after the code, each different build gets a
> folder of its own, with its own socket and its own server. So a new build
> never talks to a server started from an old one. A build that is already
> there is not copied again.

> [!NOTE]
>
> A new release of Rust can change how `DefaultHasher` calculates the code.
> Then the same build gets a new code, and is copied in once more. The old
> folder stays until you remove it, as on
> [Remove Old Builds](../inspect-stop-clean-up/remove-old-builds.md).

### 4. The client copies the server in, if needed

If the server is not there yet, the client logs `installing the server` and
copies it in. The file does not travel through `wsl.exe`'s message channel.
The distro can see your Windows drives as folders, so it reads the file
straight from Windows.

1. The client writes out the file's full Windows location, removes the
   `\\?\` that Windows puts at its start, and changes each `\` to `/`.
2. It runs `wslpath -u <path>` in the distro, which translates that location
   into the distro's own name for the same file. The client logs
   `copying into the distro`, with both locations.
3. It runs a short script in the distro to do the copy, with
   `sh -c <script> wip-install <source> <destination>`. This is the script:

```text
set -e; mkdir -p "$(dirname "$2")"; cp -f "$1" "$2.tmp"; chmod 755 "$2.tmp"; mv -f "$2.tmp" "$2"
```

In order, the script creates the folder if it is missing (`mkdir -p`), copies
the file in under a temporary name (`cp -f`), marks the copy as a program that
can run (`chmod 755`), and renames it to `wip-server` (`mv -f`). It stops at
the first of these that fails (`set -e`).

> [!WHY]
>
> The file gets the name `wip-server` only once it is fully copied and ready
> to run. So `wip-server` never exists half-copied, and the check in step 3,
> on a later connect, can never mistake a partial copy for a finished one.
> The two locations are handed to the script separately, as `$1` and `$2`,
> rather than written into it, so a location with spaces in it stays in one
> piece. `wip-install` is the name the script shows in its error messages.

### 5. The client starts the go-between

The client starts the proxy in the distro with this command, and does not
wait for it to finish:

```text
wsl.exe --distribution <name> --cd ~ --exec .local/share/wip-wip/server/<code>/wip-server proxy
```

`wsl.exe` gives the client two channels to the proxy: one to send into, the
proxy's input (stdin), and one to read from, the proxy's output (stdout).
From here on, these two channels are the client's only line to the server.
Whatever the client sends in reaches the proxy, and whatever the proxy sends
out comes back to the client.

> [!NOTE]
>
> The proxy also has a third channel, for its log lines and errors (stderr),
> and it goes straight to your window. So the proxy's log lines, such as
> `starting the server`, and its errors, such as `[Startup Error]`, show up
> where you ran the client.

### 6. The go-between finds the server, or starts it

The proxy takes the build's code from the name of the folder its own program
file is in, and works out two more locations from it:

- `wip-server.sock`, the socket: a special file that works like a private
  phone line between two programs in the same distro. The server listens on
  it, and the proxy calls it. It is in
  `$XDG_RUNTIME_DIR/wip-wip/server/<code>/`. `$XDG_RUNTIME_DIR` is your
  runtime folder, usually `/run/user/<user id>`, which is held in memory and
  emptied when the distro stops. If it is not set to a full path, the socket
  goes next to the program file instead, and a warning is logged.
- `wip-server.log`, the server's log, in
  `~/.local/state/wip-wip/server/<code>/`.

> [!WHY]
>
> These follow the XDG Base Directory standard that Linux programs share:
> installed files go in `~/.local/share`, logs in `~/.local/state`, and files
> that matter only while a program runs, such as sockets, in the runtime
> folder.

The proxy calls the server through the socket. If no server answers, it
starts one:

1. It creates the log's folder if it is missing, and opens `wip-server.log`
   to add to it, creating it if it is not there.
2. It logs `starting the server`, and starts `wip-server serve` from the same
   folder. The server's input and output are connected to nothing, its log
   lines and errors are added to the end of `wip-server.log`, and it is put in
   a process group of its own, which sets it apart from the proxy.
3. It calls the socket again every 50 milliseconds. If the server quits
   first, the proxy stops with `[Startup Error]`, naming the log to look in.
   If 5 seconds go by without an answer, it stops with `[Startup Error]` too.

> [!WHY]
>
> Because the server is set apart from the proxy, it keeps running after the
> proxy and the client have finished, and the next connect uses it again. Its
> output goes nowhere, so nothing it prints can get mixed into the messages
> the proxy passes along.

### 7. The server takes the call

When the server starts, it creates the socket's folder if it is missing, and
looks for a socket file. If there is one and
another server answers on it, this server stops with `[Startup Error]`,
because that folder already has a server running. If there is one but nobody
answers, it was left behind by a server that has since stopped: the server
logs `removing a stale socket` and deletes it.

It then opens the socket for calls, sets the socket's sticky bit, logs
`listening` with the socket's location and its version, and takes calls for
as long as it runs. It handles each call on its own, side by side with the
others, so several clients can be connected at once, each through its own
proxy.

> [!WHY]
>
> The XDG standard allows files in the runtime folder to be cleaned up from
> time to time, but not a file whose sticky bit is set. So the socket of a
> server that runs for a long time is not removed from under it.

### 8. The client asks whether the server is working

The client sends one request, a health check called `/health`, which asks the
server whether it is working. The request is an `Envelope` labelled with the
number `1` and carrying a `HealthRequest`. The client packs it as one frame,
described in [How a message is packed](#how-a-message-is-packed), and sends it
into the proxy straight away.

The proxy passes the bytes along without reading them. It does two jobs at
once: it passes what comes from the client on to the socket, and what comes
from the socket back to the client, in pieces of up to 16 KiB (about 16,000
bytes).

> [!WHY]
>
> The proxy pushes out each piece the moment it has written it. Its output
> normally holds text back until a line ends, and these messages are not
> lines of text. Without that push, an answer could sit waiting for a line
> ending that never comes.

### 9. The server answers

The server reads the request and checks its number. The number `0` is never
allowed, so a request with it gets a warning in the log and no answer. To a
`HealthRequest`, the server answers with an `Envelope` carrying the same
number and a `HealthResponse`. That holds the status `SERVING`, meaning it is
working, and the server's version, which is the project's version number in
`Cargo.toml`. A message that is itself a `HealthResponse`, or that carries
nothing, gets a warning and no answer.

The server then waits for the next request on the same call.

### 10. The connection closes

The client reads one answer from the proxy. If the connection ends before a
whole answer arrives, the client stops with `[Protocol Error]`, because the
server hung up without answering. Otherwise, it closes everything down, in
this order:

1. The client closes the proxy's input, to say it has nothing more to send,
   and waits for `wsl.exe` to finish.
2. The proxy sees its input end, and closes its sending side of the socket.
3. The server sees that no more requests are coming, and closes its end of
   the call.
4. The proxy sees the server's end close, and finishes.
5. `wsl.exe` finishes with the proxy's exit code. If that code says something
   went wrong, the client stops with `[Transport Error]`.

> [!WHY]
>
> The proxy closes only its own sending side, not the whole socket. So the
> server knows no more requests are coming, but can still send everything it
> has left. The call ends only once the server has finished.

Last, the client checks the answer: that it carries the number `1`, is a
`HealthResponse`, and has a status the client knows. Then it prints the
result:

```text
/health: serving (wip-server 0.1.0)
```

The server keeps running, and the next connect to the same build uses it
again.

## How a message is packed

Every message, in either direction, is an `Envelope`, sent as one frame: its
length, then the message itself.

| Part | What it holds |
| --- | --- |
| The first 4 bytes | How many bytes follow, as a number. Technically, an unsigned 32-bit little-endian integer. |
| The rest | The `Envelope`, written in protobuf, a compact format for structured data. |

A frame can be at most 16 MiB, about 16 million bytes. A frame that claims to
be longer is refused before any memory is set aside for it. If the connection
ends between two frames, it ended normally. If it ends partway through one,
that is an error.

The messages are defined in `crates/wip-proto/proto/wip/v1/`, and turned into
Rust code when the project is built, by tools called protox and prost.

| Message | Field | Kind | What it holds |
| --- | --- | --- | --- |
| `Envelope` | `id` | A whole number, zero or more (`uint64`) | The request's number. An answer carries the number of the request it answers. `0` is never allowed, because a number that was never filled in reads as `0`. |
| `Envelope` | `payload` | One of `health_request`, `health_response` | What the envelope carries. |
| `HealthRequest` | | | Nothing. Asks the server whether it is working. |
| `HealthResponse` | `status` | `HealthStatus` | `HEALTH_STATUS_SERVING` when the server is working; `HEALTH_STATUS_UNSPECIFIED` when the status was never filled in. |
| `HealthResponse` | `server_version` | Text (`string`) | The version of the server that answered. |

## Where the output goes

Each program has two outputs: its main output (stdout), and a second one for
log lines and errors (stderr). The proxy's main output carries the server's
answers back to the client, so nothing else may go there. That is why every
log line goes to the second output:

| Program | Main output (stdout) | Log lines and errors (stderr) |
| --- | --- | --- |
| `wip-client` | The result: the `/health` line, or one `connect` line per distro. | Its log lines and errors. |
| `wip-server proxy` | Only the server's answers. | Its log lines and errors, shown in your window. |
| `wip-server serve` | Nothing. | Its log lines and errors, added to `wip-server.log` in `~/.local/state/wip-wip/server/<code>/`. |

How much each program logs is set by an environment setting called
`RUST_LOG`. When it is not set, each logs at the normal level, `info`.
Setting `RUST_LOG` on Windows affects only the client, because `wsl.exe`
passes no Windows setting into the distro unless it is named in another
setting, `WSLENV`. [Configure](../configure/README.md) shows how to see the
server's more detailed `debug` lines.

## Every wsl.exe command one connect runs

`…` stands for `wsl.exe --distribution <name> --cd ~`.

| Command | When it runs |
| --- | --- |
| `wsl.exe --list --quiet` | On every connect. |
| `… --exec uname -m` | On every connect. |
| `… --exec test -x .local/share/wip-wip/server/<code>/wip-server` | On every connect. |
| `… --exec wslpath -u <path>` | Only when the build is not installed. |
| `… --exec sh -c <script> wip-install <source> <destination>` | Only when the build is not installed. |
| `… --exec .local/share/wip-wip/server/<code>/wip-server proxy` | On every connect, and kept running until the client closes its input. |

With `RUST_LOG` set to `debug`, the client logs each of these in full, as
`running` for the ones it waits to finish, and as `spawning` for the proxy,
which it leaves running.
