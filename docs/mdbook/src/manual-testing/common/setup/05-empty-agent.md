# 05. Empty Agent Setup

> [!PURPOSE]
>
> Records the keys the SSH agent holds, checks they are only `~/.ssh/id_ed25519`, then removes every key from the agent.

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

### 3. Record the agent's keys

> [!WHY]
>
> The teardown compares the agent's keys with this record.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-add -l | Set-Content -Path "$env:TEMP\wip-wip-test\ssh-add-l.txt"
```

```text expected-result
```

### 4. Check the agent holds only your key

> [!WHY]
>
> The teardown can add back only `~/.ssh/id_ed25519`, the one key it has a file for, so the agent must hold no other.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
$mine = (ssh-keygen -lf "$HOME\.ssh\id_ed25519.pub").Split(' ')[1]
$held = @(Get-Content "$env:TEMP\wip-wip-test\ssh-add-l.txt" | ForEach-Object { $_.Split(' ')[1] })
if ($held.Count -eq 1 -and $held[0] -eq $mine) { 'The agent holds only ~/.ssh/id_ed25519.' } else { Remove-Item -Recurse -Force "$env:TEMP\wip-wip-test"; Write-Error 'Stopped: this test needs an SSH agent holding only ~/.ssh/id_ed25519, and this one holds other keys. Nothing was changed. Removing the other keys is your choice.' }
```

> [!WARNING]
>
> If it prints an error instead, stop here, and run neither the test nor its teardown.
>
> The setup deleted its record and changed nothing else.

```text expected-result
The agent holds only ~/.ssh/id_ed25519.
```

### 5. Remove every key from the agent

> [!WHY]
>
> The test needs an agent that answers but holds no keys.

> [!CAUTION]
>
> This removes every key from the agent, including the copies the Windows agent keeps for later sessions.
>
> The teardown adds `~/.ssh/id_ed25519` back.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-add -D
```

```text expected-result
All identities removed.
```

### 6. Check the agent is empty

> [!WHY]
>
> This confirms the test starts with an agent that holds no keys.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-add -l
```

```text expected-result
The agent has no identities.
```
