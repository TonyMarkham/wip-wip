# Uninstall Every Build

> [!PURPOSE]
>
> Stop and delete every installed build.

> [!SETUP]
>
> [Open a Shell in the Distro](open-a-shell-in-the-distro.md)

## Uninstall

### 1. Uninstall every build

> [!WHY]
>
> Stopping every server first means none keeps running from a deleted folder.
> The next `connect` installs the current build again.

> [!CAUTION]
>
> This deletes every installed build and its log. It cannot be undone.

```bash shell-linux
{
  pkill -f '[w]ip-server serve'
  while pgrep -f '[w]ip-server serve' > /dev/null; do sleep 0.1; done
  rm -rf ~/.wip/server
  echo 'PASS: the server is uninstalled'
}
```

```text expected-result __unverified__
PASS: the server is uninstalled
```

> [!TEARDOWN]
>
> [Leave the Shell](leave-the-shell.md)
