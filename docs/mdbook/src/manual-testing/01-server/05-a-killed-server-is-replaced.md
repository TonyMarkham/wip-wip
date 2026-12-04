# 5. A Killed Server Is Replaced

> [!PURPOSE]
>
> After the server is killed, the next `client health` starts a new server, because a killed server never leaves its lock behind.

> [!SETUP]
>
> No setup is needed.

### 1. Start a server through the client

> [!WHY]
>
> This is the server step 3 kills.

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

### 2. Record the server's process ID

> [!WHY]
>
> Step 5 checks that the server replacing it is a different one.
>
> `$first` keeps the ID, and there must be exactly one.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
($first = @(Get-Process wip-wip-server).Id).Count
```

```text expected-result
1
```

### 3. Kill the server

> [!WHY]
>
> A killed server gets no chance to release its lock itself.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Stop-Process -Name wip-wip-server -Force
```

```text expected-result
```

### 4. Ask for the server's health again

> [!WHY]
>
> No server answers, so the client must start a new one, which must be able to take the lock.

> [!NOTE]
>
> The number after `pid` is the new server's process ID, and differs from the one step 1 printed.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe health
```

```text expected-result
server: running, pid 12345
```

### 5. Check the killed server is gone

> [!WHY]
>
> The server answering must be a new one, not the one step 3 killed.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
@(Get-Process wip-wip-server).Id -contains $first[0]
```

```text expected-result
False
```

### 6. Check only the new server runs

> [!WHY]
>
> The one `wip-wip-server` process running must be the server step 4 started, and it must still answer.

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
> [6. An Administrator's Server Refuses You](06-an-administrators-server-refuses-you.md)
