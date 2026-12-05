# Stop the Current Build's Server

> [!PURPOSE]
>
> Stop the server of the current build.

> [!SETUP]
>
> [Open a Shell in the Distro](open-a-shell-in-the-distro.md)

## Stop

### 1. Stop the current build's server

> [!NOTE]
>
> The socket file stays behind until the distro stops. The next server
> started for that build removes it and logs `removing a stale socket`.

```bash shell-linux
{
  BUILD_DIR=$(for d in ~/.local/share/wip-wip/server/*/; do cmp -s "${d}wip-server" target/x86_64-unknown-linux-musl/release/wip-server && echo "${d%/}"; done)
  if [ -z "$BUILD_DIR" ]; then
    echo 'FAIL: the current build is not installed in this distro'
  else
    pkill -f "$BUILD_DIR/[w]ip-server serve"
    while pgrep -f "$BUILD_DIR/[w]ip-server serve" > /dev/null; do sleep 0.1; done
    echo 'PASS: the current build has no running server'
  fi
}
```

```text expected-result __unverified__
PASS: the current build has no running server
```

> [!TEARDOWN]
>
> [Leave the Shell](leave-the-shell.md)
