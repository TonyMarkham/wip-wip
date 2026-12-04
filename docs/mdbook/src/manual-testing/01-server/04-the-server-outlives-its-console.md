# 4. The Server Outlives Its Console

> [!PURPOSE]
>
> A server a client started in a console window keeps running after that window is closed.

> [!SETUP]
>
> No setup is needed.

### 1. Open a plain console in the repository root

> [!WHY]
>
> Windows' management service starts this console, so it is neither a tab of a terminal app nor a child of your console.
>
> A terminal that keeps its programs in a job can stop the server breaking away, and the server then closes with it.

> [!NOTE]
>
> A new console window opens.
>
> `0` means Windows started it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
(Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = 'conhost.exe pwsh'; CurrentDirectory = "$PWD" }).ReturnValue
```

```text expected-result
0
```

### 2. Check the new window

> [!WHY]
>
> It must be a plain console, started by `conhost`, and it must be in the repository root, where the client is.

> [!IMPORTANT]
>
> Run in: the window step 1 opened.

```powershell shell-windows
(Get-Process -Id $PID).Parent.ProcessName; Test-Path .\target\debug\client.exe
```

```text expected-result
conhost
True
```

### 3. Start the server from that window

> [!WHY]
>
> The server this starts is the one that must outlive the window.

> [!NOTE]
>
> The number after `pid` is the server's process ID, and differs from run to run.

> [!IMPORTANT]
>
> Run in: the window step 1 opened.

```powershell shell-windows
.\target\debug\client.exe health
```

```text expected-result
server: running, pid 12345
```

### 4. Record the server's process ID in your own console

> [!WHY]
>
> Steps 5 and 6 check that the same server is still running after the window closes.
>
> `$server` keeps the ID, and there must be exactly one.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
($server = @(Get-Process wip-wip-server).Id).Count
```

```text expected-result
1
```

### 5. Close that window, then check the server still runs

> [!WHY]
>
> Closing a console ends the programs attached to it, and the server must not be one of them, so the same server must still be the only one running.

> [!NOTE]
>
> Close the window step 1 opened with its close button first.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
"$(@(Get-Process wip-wip-server -ErrorAction SilentlyContinue).Id)" -eq "$server"
```

```text expected-result
True
```

### 6. Ask for the server's health

> [!WHY]
>
> The server that outlived the window must still answer, with the same process ID.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
"server: running, pid $server" -eq (.\target\debug\client.exe health)
```

```text expected-result
True
```

> [!TEARDOWN]
>
> [01. Server](../common/teardown/01-server.md)

> [!NEXT]
>
> [5. A Killed Server Is Replaced](05-a-killed-server-is-replaced.md)
