# 2. Later Requests Reuse The Server

> [!PURPOSE]
>
> A second `client health` is answered by the server the first one started.

> [!SETUP]
>
> No setup is needed.

### 1. Ask the server for its health

> [!WHY]
>
> This starts the server the second request must reuse.

> [!NOTE]
>
> The number after `pid` is the server's process ID, and differs from run to run.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe health
```

```text expected-result
server: running, pid 12345
```

### 2. Ask again

> [!WHY]
>
> A server is running, so the client must connect to it instead of starting another, and print the process ID of the one `wip-wip-server` process that is running.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
"server: running, pid $(@(Get-Process wip-wip-server).Id -join ',')" -eq (.\target\debug\client.exe health)
```

```text expected-result
True
```

> [!TEARDOWN]
>
> [01. Server](../common/teardown/01-server.md)

> [!NEXT]
>
> [3. A Second Server Stops At Once](03-a-second-server-stops-at-once.md)
