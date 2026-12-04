# 1. The Client Starts The Server

> [!PURPOSE]
>
> With no server running, `client health` starts a server that keeps running.

> [!SETUP]
>
> No setup is needed.

### 1. Check no server is running

> [!WHY]
>
> The client must be the one that starts the server.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

> [!WARNING]
>
> If a process is listed, the machine is not as `00. Before You Start` left it: run that page's step 1, then start this test again.

```text expected-result
```

### 2. Ask the server for its health

> [!WHY]
>
> No server answers, so the client must start one and then print its answer, `server: running, pid ` and the server's process ID.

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

### 3. Check the process ID is the running server's

> [!WHY]
>
> The process ID the client prints must be the one `wip-wip-server` process that is running.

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
> [2. Later Requests Reuse The Server](02-later-requests-reuse-the-server.md)
