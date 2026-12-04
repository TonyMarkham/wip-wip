# 3. A Second Server Stops At Once

> [!PURPOSE]
>
> A server started by hand while another runs stops at once, without failing, because another server already owns this user's socket.

> [!SETUP]
>
> No setup is needed.

### 1. Start a server through the client

> [!WHY]
>
> The server started by hand in step 2 must find this one already running.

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

### 2. Start a second server by hand

> [!WHY]
>
> The server holds a lock for as long as it runs, so a second one must see it and stop instead of serving.
>
> `RUST_LOG` set to `info` makes it log why it stopped.

> [!NOTE]
>
> The `ForEach-Object` part keeps only each log line's level and message, dropping its time and colours, which change from run to run.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$env:RUST_LOG = 'info'
.\target\debug\wip-wip-server.exe 2>&1 | ForEach-Object { "$_" -replace '\e\[[\d;]*m', '' -replace '^\S+\s+(\w+)\s.*: (.*)$', '$1 $2' }
```

```text expected-result
INFO another server already owns this user's socket
```

### 3. Check its exit code

> [!WHY]
>
> Finding a server already running is not a failure, so the second server must exit with code 0.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$LASTEXITCODE
```

```text expected-result
0
```

### 4. Check only the first server runs

> [!WHY]
>
> The second server stopped, so the one `wip-wip-server` process running must be the server from step 1, and it must still answer.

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
> [4. The Server Outlives Its Console](04-the-server-outlives-its-console.md)
