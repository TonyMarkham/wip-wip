# 06. SSH Agent Service Teardown

> [!PURPOSE]
>
> Puts the `ssh-agent` service's startup type and status back as the setup recorded them, and deletes `$env:TEMP\wip-wip-test`.

### 1. Stop the server

> [!WHY]
>
> The next test must start with no server running.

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
> This confirms the server is gone before the agent comes back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

```text expected-result
```

### 3. Put the service back as it was

> [!WHY]
>
> The setup stopped the service, and the record says how it started and whether it ran.

> [!NOTE]
>
> If the setup stopped before step 3, there is no record, and this prints errors saying so; the setup did not change the service, so go on.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Use the PowerShell 7 console the setup opened with **Run as administrator**, or open a new one with **Run as administrator** and approve the prompt.
>
> > [!IMPORTANT]
> >
> > Run in: an elevated console.
>
> ```powershell shell-windows
> $status, $startType = Get-Content "$env:TEMP\wip-wip-test\ssh-agent-service.txt"
> Set-Service ssh-agent -StartupType $startType
> if ($status -eq 'Running') { Start-Service ssh-agent }
> ```
>
> ```text expected-result
> ```

### 4. Compare the service with the record

> [!WHY]
>
> This confirms the service is back as the setup found it.

> [!NOTE]
>
> Close the elevated console after this step.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$service = Get-Service ssh-agent
Compare-Object (Get-Content "$env:TEMP\wip-wip-test\ssh-agent-service.txt") "$($service.Status)", "$($service.StartType)"
```

```text expected-result
```

### 5. Delete the test folder

> [!WHY]
>
> The setup made `$env:TEMP\wip-wip-test` after checking it did not exist, so everything in it belongs to this test.

> [!CAUTION]
>
> This deletes `$env:TEMP\wip-wip-test` and everything in it, including the record.
>
> Run it only after step 4 printed nothing.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
if (Test-Path "$env:TEMP\wip-wip-test") { Remove-Item -Recurse -Force "$env:TEMP\wip-wip-test" }
```

```text expected-result
```

### 6. Check the test folder is gone

> [!WHY]
>
> This confirms the machine is back as `00. Before You Start` left it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Test-Path "$env:TEMP\wip-wip-test"
```

```text expected-result
False
```
