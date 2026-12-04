# 01. Server Teardown

> [!PURPOSE]
>
> Stops the server a test started, so the next test starts with no server running.

### 1. Stop the server

> [!WHY]
>
> The next test must start with no server running, and a server left running locks `target\debug\wip-wip-server.exe` against the next build.

> [!NOTE]
>
> If the test stopped before a server started, this finds none to stop.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue | Stop-Process -Force
```

```text expected-result
```

### 2. Check no server is running

> [!WHY]
>
> This confirms the machine is back as `00. Before You Start` left it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

```text expected-result
```
