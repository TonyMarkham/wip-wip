# 04. SSH Agent Service Setup

> [!PURPOSE]
>
> Records the `ssh-agent` service's status and startup type, then stops it.

### 1. Check nothing from an earlier run is in the way

> [!WHY]
>
> The record goes in `$env:TEMP\wip-wip-test`, and the teardown deletes that folder, so the folder must not exist yet.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Test-Path "$env:TEMP\wip-wip-test"
```

> [!WARNING]
>
> If it prints `True`, stop here: an earlier test's teardown did not finish.
>
> Run the teardown of the test that made the folder, then start this setup again.

```text expected-result
False
```

### 2. Create the test folder

> [!WHY]
>
> The record goes in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Record the service's status and startup type

> [!WHY]
>
> The teardown puts both back as they are now.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$service = Get-Service ssh-agent
Set-Content "$env:TEMP\wip-wip-test\ssh-agent-service.txt" "$($service.Status)", "$($service.StartType)"
```

```text expected-result
```

### 4. Stop the service

> [!WHY]
>
> With the service stopped, nothing answers at the agent's pipe.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator** and approve the prompt.
>
> > [!IMPORTANT]
> >
> > Run in: an elevated console.
>
> ```powershell shell-windows
> Stop-Service ssh-agent
> ```
>
> ```text expected-result
> ```

### 5. Check the service is stopped

> [!WHY]
>
> This confirms the test starts with no agent running.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
(Get-Service ssh-agent).Status
```

```text expected-result
Stopped
```
