# 6. An Administrator's Server Refuses You

> [!PURPOSE]
>
> A server started as administrator refuses the client in an ordinary console, which then starts no second server.

> [!SETUP]
>
> No setup is needed.

### 1. Copy a command that moves to the repository root

> [!WHY]
>
> An elevated console opens in another folder, and step 2 pastes this command there to move it to the repository root, where the client is.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Set-Clipboard -Value "Set-Location -LiteralPath '$((Get-Location).Path)'"
```

```text expected-result
```

### 2. Open an elevated console, paste the command and press Enter

> [!WHY]
>
> The server step 3 starts from this console runs as administrator.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator** and approve the prompt.
> >
> > Paste with **Ctrl+V** and press Enter.
>
> > [!IMPORTANT]
> >
> > Run in: the elevated console you just opened.
>
> ```text expected-result
> ```

### 3. Start a server from the elevated console

> [!WHY]
>
> A server started as administrator runs with rights an ordinary console's client does not have.

> [!NOTE]
>
> The number after `pid` is the server's process ID, and differs from run to run.

> [!ELEVATED]
>
> > [!IMPORTANT]
> >
> > Run in: the elevated console step 2 opened.
>
> ```powershell shell-windows
> .\target\debug\client.exe health
> ```
>
> ```text expected-result
> server: running, pid 12345
> ```

### 4. Ask for the server's health from your own console

> [!WHY]
>
> The server is there but refuses this client, and starting another server would not help.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe health
```

> [!NOTE]
>
> The part in square brackets is where in the client's source the error was raised, so it changes when that code changes.

```text expected-result
the server refused the connection: Access is denied. (os error 5) [crates\client\src\server_connection.rs:174:24]
```

### 5. Count the servers

> [!WHY]
>
> The client must not have started a second server.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
@(Get-Process wip-wip-server).Count
```

```text expected-result
1
```

> [!TEARDOWN]
>
> [02. Elevated Server](../common/teardown/02-elevated-server.md)

> [!NEXT]
>
> [7. A Request Stops When Its Client Goes Away](07-a-request-stops-when-its-client-goes-away.md)
