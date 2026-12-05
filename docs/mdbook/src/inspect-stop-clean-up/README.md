# Inspect

> [!PURPOSE]
>
> Find the installed server and read its log.

The server keeps running after the client exits. Each build is installed in
its own folder, `~/.local/share/wip-wip/server/<hash>/`, named after a hash of
the binary. The server's log and socket are in folders named after the same
hash:

| File | Folder |
| --- | --- |
| `wip-server`, the binary | `~/.local/share/wip-wip/server/<hash>/` |
| `wip-server.log`, the log | `~/.local/state/wip-wip/server/<hash>/` |
| `wip-server.sock`, the socket | `$XDG_RUNTIME_DIR/wip-wip/server/<hash>/` |

`$XDG_RUNTIME_DIR` is your runtime folder, usually `/run/user/<user id>`. It
is held in memory and emptied when the distro stops. If it is not set, the
socket goes next to the binary instead, and the server logs a warning.

There is no stop command in the POC. Servers and folders from old builds are
not cleaned up automatically: a rebuilt server is installed into a new folder
and started from there, and the old server keeps running until you stop it.

Every block on this page, and on the Tasks pages that stop servers and remove
builds, finds the current build for itself: the installed folder whose
`wip-server` matches the one in `target/`. Those Tasks pages are:

| Page | What it does |
| --- | --- |
| [Stop the Current Build's Server](stop-the-current-builds-server.md) | Stops the server of the current build. |
| [Stop Every Server](stop-every-server.md) | Stops the server of every build. |
| [Remove Old Builds](remove-old-builds.md) | Stops and deletes every build other than the current one. |
| [Uninstall Every Build](uninstall-every-build.md) | Stops and deletes every build. |

> [!SETUP]
>
> [Open a Shell in the Distro](open-a-shell-in-the-distro.md)

## Inspect

### 1. Show the current build and its log

```bash shell-linux
{
  BUILD_DIR=$(for d in ~/.local/share/wip-wip/server/*/; do cmp -s "${d}wip-server" target/x86_64-unknown-linux-musl/release/wip-server && echo "${d%/}"; done)
  if [ -z "$BUILD_DIR" ]; then
    echo 'FAIL: the current build is not installed in this distro; connect first'
  else
    HASH=$(basename "$BUILD_DIR")
    SOCKET_DIR=${XDG_RUNTIME_DIR:+$XDG_RUNTIME_DIR/wip-wip/server/$HASH}
    echo "$BUILD_DIR"
    ls -l "$BUILD_DIR/wip-server" "${SOCKET_DIR:-$BUILD_DIR}/wip-server.sock"
    cat ~/.local/state/wip-wip/server/"$HASH"/wip-server.log
  fi
}
```

> [!EXPECTED]
>
> The build folder's path; then `wip-server`, and `wip-server.sock`, whose
> mode starts with `s` and ends with `t`; then the log. The log has an
> `INFO` line `listening`, with the socket path and version, for each start,
> preceded by `removing a stale socket` when a previous server left its
> socket behind.

### 2. Show every build and every running server

```bash shell-linux
{
  ls -lt ~/.local/share/wip-wip/server/ 2> /dev/null || echo 'No build is installed'
  pgrep -af '[w]ip-server serve' || echo 'No server is running'
}
```

> [!EXPECTED]
>
> One 16-digit hex folder per installed build, newest first. Then one line per
> running server: its process id and its command line, which holds the build
> folder it runs from.

> [!TEARDOWN]
>
> [Leave the Shell](leave-the-shell.md)
