# 2. Docker Desktop

> [!PURPOSE]
>
> Installs Docker Desktop, the app that runs containers on Windows, gives your account permission to use it, starts it, and checks it answers.

> [!IMPORTANT]
>
> Docker Desktop is free for personal use, learning, open-source projects and small businesses. Larger companies need a paid Docker subscription. Read Docker's agreement before you accept it in step 8.

### 1. Check whether Docker Desktop is installed

> [!WHY]
>
> If it is already installed, there is no need to install it again.

```powershell shell-windows
Test-Path "$env:ProgramFiles\Docker\Docker\Docker Desktop.exe"
```

> [!NOTE]
>
> If it prints `True`, Docker Desktop is installed: go to step 3.
>
> If it prints `False`, go to step 2.

```text expected-result
False
```

### 2. Install Docker Desktop

> [!IMPORTANT]
>
> Skip this step if step 1 printed `True`.

> [!WHY]
>
> winget is the app installer that comes with Windows.
>
> The options after `--override` install Docker Desktop for everyone on this PC, which Windows containers need, and set it to start with Windows containers.

> [!NOTE]
>
> Windows asks for administrator permission part-way through: approve the prompt.

> [!WARNING]
>
> The download is several hundred megabytes, and the install then runs for several minutes without printing anything. Do not close the console until winget prints `Successfully installed`.
>
> If it ends with anything else, stop here and report what it printed.

```powershell shell-windows
winget install --exact --id Docker.DockerDesktop --source winget --override "install --quiet --backend=windows"
```

> [!NOTE]
>
> It shows its progress and the version it installs first, and those vary. The last line is:

```text expected-result
Successfully installed
```

### 3. Check you have permission to use Docker

> [!WHY]
>
> Docker only answers members of a Windows group called `docker-users`.
>
> When you join a group, Windows only gives you its permission the next time you sign in, so this checks your current sign-in.

```powershell shell-windows
[bool](whoami /groups /fo csv | ConvertFrom-Csv | Where-Object 'Group Name' -like '*\docker-users')
```

> [!NOTE]
>
> If it prints `True`, go to step 7.
>
> If it prints `False`, go to step 4.

```text expected-result
False
```

### 4. Add yourself to `docker-users`

> [!IMPORTANT]
>
> Skip this step if step 3 printed `True`.

> [!WHY]
>
> The installer usually adds you, but not always, such as when an administrator account other than yours installed it.

> [!ELEVATED]
>
> > [!IMPORTANT]
> >
> > Run it in your own console, not one opened with **Run as administrator**. It asks for administrator permission itself, so it adds the account you are signed in as. Approve the prompt.
>
> ```powershell shell-windows
> Start-Process net.exe -Verb RunAs -Wait -ArgumentList 'localgroup', 'docker-users', (whoami), '/add'
> ```
>
> > [!NOTE]
> >
> > A window flashes up and closes. If you were already in the group, it fails in that window, which is fine: you just need to sign in again.
>
> ```text expected-result
> ```

### 5. Sign out and back in

> [!IMPORTANT]
>
> Skip this step if step 3 printed `True`.

> [!WHY]
>
> Signing in again gives you the `docker-users` permission.

> [!WARNING]
>
> This signs you out of Windows at once and closes every app. Save your work and close every other app first.

```powershell shell-windows
logoff
```

```text expected-result
```

### 6. Check you have permission to use Docker again

> [!IMPORTANT]
>
> Skip this step if step 3 printed `True`.

> [!WHY]
>
> This confirms the new sign-in has the permission.

> [!NOTE]
>
> Sign back in, then open a new PowerShell 7 console.

```powershell shell-windows
[bool](whoami /groups /fo csv | ConvertFrom-Csv | Where-Object 'Group Name' -like '*\docker-users')
```

> [!WARNING]
>
> If it prints `False`, go back to step 4.

```text expected-result
True
```

### 7. Check whether Docker is already running

> [!WHY]
>
> If Docker Desktop is already running, it answers with the kind of containers it runs, `windows` or `linux`, and there is nothing to start.

```powershell shell-windows
docker version --format '{{.Server.Os}}'
```

> [!NOTE]
>
> If it prints `windows` or `linux`, Docker is running: go to [3. Windows Containers](03-windows-containers.md).
>
> If it prints an error, such as one starting `error during connect`, Docker is not running: go to step 8.

> [!WARNING]
>
> If it says `docker` is not recognized, this console was opened before Docker was installed: open a new PowerShell 7 console and run this step again.

```text expected-result
failed to connect to the docker API at npipe:////./pipe/dockerDesktopWindowsEngine; check if the path is correct and if the daemon is running: open //./pipe/dockerDesktopWindowsEngine: The system cannot find the file specified.
```

### 8. Start Docker Desktop

> [!IMPORTANT]
>
> Skip this step if step 7 printed `windows` or `linux`.

> [!WHY]
>
> Docker only runs containers while Docker Desktop is running.

> [!NOTE]
>
> The first time it starts, Docker Desktop shows Docker's agreement. Read it, and accept it if it applies to you. It may then ask you to sign in or answer a survey: you can skip both.

> [!WARNING]
>
> The command finishes at once, but Docker takes a minute or more to get going, and nothing in the console tells you when it has. Wait until the Docker Desktop window says the engine is running before step 9.

```powershell shell-windows
Start-Process "$env:ProgramFiles\Docker\Docker\Docker Desktop.exe"
```

```text expected-result
```

### 9. Check Docker answers

> [!IMPORTANT]
>
> Skip this step if step 7 printed `windows` or `linux`.

> [!WHY]
>
> This confirms Docker Desktop started and lets you use it.

```powershell shell-windows
docker version --format '{{.Server.Os}}'
```

> [!WARNING]
>
> If it prints an error starting `error during connect`, Docker has not finished starting: wait a minute and run this step again.
>
> If the error says access is denied, you do not have permission yet: go back to step 3.

> [!NOTE]
>
> `linux` also means Docker answers. The next page switches it to Windows containers.

```text expected-result
windows
```

> [!NEXT]
>
> [3. Windows Containers](03-windows-containers.md)
