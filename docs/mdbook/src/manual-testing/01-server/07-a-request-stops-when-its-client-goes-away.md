# 7. A Request Stops When Its Client Goes Away

> [!PURPOSE]
>
> When a `client fetch` is stopped with Ctrl+C while it downloads, the server stops the fetch and goes on answering.

> [!SETUP]
>
> [01. Large Repository](../common/setup/01-large-repository.md)

### 1. Open a second console in the repository root

> [!WHY]
>
> The server started by hand in step 2 runs in this console, and shows its log there.

> [!NOTE]
>
> A new PowerShell 7 window opens.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Start-Process pwsh -WorkingDirectory "$PWD"
```

```text expected-result
```

### 2. Start the server by hand in the second console

> [!WHY]
>
> A client starts its server with nowhere to log, so the server must be started by hand to show its log.
>
> `RUST_LOG` set to `info` makes it log when a client goes away.

> [!NOTE]
>
> The `ForEach-Object` part keeps only each log line's level and message, dropping its time and colours, which change from run to run.

> [!IMPORTANT]
>
> Run in: the second console step 1 opened.

```powershell shell-windows
$env:RUST_LOG = 'info'
.\target\debug\wip-wip-server.exe 2>&1 | ForEach-Object { "$_" -replace '\e\[[\d;]*m', '' -replace '^\S+\s+(\w+)\s.*: (.*)$', '$1 $2' }
```

> [!NOTE]
>
> The server logs nothing until a client goes away, so this console stays blank and busy: that is the server running.
>
> Leave it as it is, and go back to your own console for step 3.

```text expected-result
```

### 3. Check the server is running

> [!WHY]
>
> The second console shows nothing, so this confirms the server from step 2 started and is the only one.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
@(Get-Process wip-wip-server).Count
```

```text expected-result
1
```

### 4. Fetch the large repository, and stop it with Ctrl+C after 30 seconds

> [!WHY]
>
> `rust-lang/rust` is large enough that the fetch is still downloading after 30 seconds, so the client goes away before the server's work finishes.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\rust"
```

> [!NOTE]
>
> The client shows nothing while the fetch downloads, so this console stays blank and busy: that is the fetch running.
>
> After 30 seconds, press Ctrl+C, and your prompt comes back.

```text expected-result
```

### 5. Read the server's log in the second console

> [!WHY]
>
> The server must notice that the client went away, and stop the download instead of finishing it.

```text expected-result
INFO the client went away before the blocking work finished, so its result is dropped
```

### 6. Check the server still answers

> [!WHY]
>
> Stopping one request must leave the server you started in step 2 answering the next.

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
> [03. Large Repository](../common/teardown/03-large-repository.md)

> [!NEXT]
>
> [02. Branches](../02-branches/README.md)
