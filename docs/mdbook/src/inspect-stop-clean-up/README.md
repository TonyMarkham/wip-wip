# Inspect

> [!PURPOSE]
>
> Find the installed server and read its log.

The server keeps running after the client exits. Each build is installed in
its own folder, `~/.wip/server/<hash>/`, named after a hash of the binary.
The server's socket, `wip-server.sock`, and its log, `wip-server.log`, sit next
to the binary in that folder.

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
  BUILD_DIR=$(for d in ~/.wip/server/*/; do cmp -s "${d}wip-server" target/x86_64-unknown-linux-musl/release/wip-server && echo "${d%/}"; done)
  if [ -z "$BUILD_DIR" ]; then
    echo 'FAIL: the current build is not installed in this distro; connect first'
  else
    echo "$BUILD_DIR"
    ls -l "$BUILD_DIR"
    cat "$BUILD_DIR/wip-server.log"
  fi
}
```

> [!EXPECTED]
>
> The build folder's path; its files: `wip-server`, `wip-server.log`, and
> `wip-server.sock`, whose mode starts with `s`; then the log. The log has an
> `INFO` line `listening`, with the socket path and version, for each start,
> preceded by `removing a stale socket` when a previous server left its
> socket behind.

### 2. Show every build and every running server

```bash shell-linux
{
  ls -lt ~/.wip/server/ 2> /dev/null || echo 'No build is installed'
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
