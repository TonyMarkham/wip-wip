# Remove Old Builds

> [!PURPOSE]
>
> Stop and delete every build other than the current one.

> [!SETUP]
>
> [Open a Shell in the Distro](open-a-shell-in-the-distro.md)

## Remove

### 1. Remove old builds

> [!WHY]
>
> Old builds are never removed for you. This stops the server of every build
> other than the current one, and deletes its folder. If the current build is
> not installed, it removes nothing.

> [!CAUTION]
>
> This deletes the old builds and their logs. It cannot be undone.

```bash shell-linux
{
  BUILD_DIR=$(for d in ~/.wip/server/*/; do cmp -s "${d}wip-server" target/x86_64-unknown-linux-musl/release/wip-server && echo "${d%/}"; done)
  if [ -z "$BUILD_DIR" ]; then
    echo 'FAIL: the current build is not installed in this distro; nothing removed'
  else
    for d in ~/.wip/server/*/; do
      [ "${d%/}" = "$BUILD_DIR" ] && continue
      pkill -f "${d}[w]ip-server serve"
      rm -rf "$d"
    done
    ls ~/.wip/server/
  fi
}
```

> [!EXPECTED]
>
> Only the current build's folder is listed.

> [!TEARDOWN]
>
> [Leave the Shell](leave-the-shell.md)
