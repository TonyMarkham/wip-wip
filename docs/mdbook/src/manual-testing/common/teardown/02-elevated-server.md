# 02. Elevated Server Teardown

> [!PURPOSE]
>
> Stops the server a test started as administrator, which an ordinary console cannot stop.

### 1. Stop the server from an elevated console

> [!WHY]
>
> The server runs as administrator, so only an elevated console may stop it.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Use the PowerShell 7 console the test opened with **Run as administrator**, or open a new one with **Run as administrator** and approve the prompt.
>
> > [!IMPORTANT]
> >
> > Run in: an elevated console.
>
> ```powershell shell-windows
> Get-Process wip-wip-server -ErrorAction SilentlyContinue | Stop-Process -Force
> ```
>
> ```text expected-result
> ```

### 2. Close the elevated console

> [!WHY]
>
> Every other test runs from an ordinary console, and a client run from the elevated one would start a server as administrator again.

> [!NOTE]
>
> The elevated console's window closes.

> [!ELEVATED]
>
> > [!IMPORTANT]
> >
> > Run in: the elevated console from step 1.
>
> ```powershell shell-windows
> exit
> ```
>
> ```text expected-result
> ```

### 3. Check no server is running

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
