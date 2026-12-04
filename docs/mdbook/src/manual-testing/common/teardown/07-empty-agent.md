# 07. Empty Agent Teardown

> [!PURPOSE]
>
> Adds `~/.ssh/id_ed25519` back to the SSH agent, compares the agent's keys with the setup's record, and deletes `$env:TEMP\wip-wip-test`.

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
> This confirms the server is gone before the agent changes again.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Get-Process wip-wip-server -ErrorAction SilentlyContinue
```

```text expected-result
```

### 3. Add your key back to the agent

> [!WHY]
>
> The setup removed it with every other key.

> [!NOTE]
>
> If your key has a passphrase, `ssh-add` asks for it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
ssh-add -q "$HOME\.ssh\id_ed25519"
```

```text expected-result
```

### 4. Compare the agent's keys with the record

> [!WHY]
>
> This confirms the agent holds what it held before the setup.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Compare-Object (Get-Content "$env:TEMP\wip-wip-test\ssh-add-l.txt") (ssh-add -l)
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
