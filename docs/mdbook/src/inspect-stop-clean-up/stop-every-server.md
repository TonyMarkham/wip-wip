# Stop Every Server

> [!PURPOSE]
>
> Stop the server of every build.

> [!SETUP]
>
> [Open a Shell in the Distro](open-a-shell-in-the-distro.md)

## Stop

### 1. Stop every server

```bash shell-linux
{
  pkill -f '[w]ip-server serve'
  while pgrep -f '[w]ip-server serve' > /dev/null; do sleep 0.1; done
  echo 'PASS: no server is running'
}
```

```text expected-result
PASS: no server is running
```

> [!TEARDOWN]
>
> [Leave the Shell](leave-the-shell.md)
