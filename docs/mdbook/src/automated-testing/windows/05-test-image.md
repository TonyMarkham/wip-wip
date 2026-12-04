# 5. Test Image

> [!PURPOSE]
>
> Builds `wip-wip-test:ltsc2025`, an image with the tools the book's tests use, and checks each one:
>
> - PowerShell 7;
> - Git for Windows, with Git Credential Manager;
> - OpenSSH, with its `ssh-agent` service;
> - the Visual C++ runtime, which the client and server need to start.

> [!NOTE]
>
> Run every step from the repository root.

### 1. Check whether the Dockerfile exists

> [!WHY]
>
> A Dockerfile is the recipe Docker follows to build an image. This one lives in the repository at `docker\windows\Dockerfile`.

```powershell shell-windows
Test-Path docker\windows\Dockerfile
```

> [!NOTE]
>
> If it prints `True`, check the file matches the one in step 3, then go to step 4.
>
> If it prints `False`, go to step 2.

```text expected-result
False
```

### 2. Create the Dockerfile's folder

> [!IMPORTANT]
>
> Skip this step if step 1 printed `True`.

> [!WHY]
>
> Docker reads the recipe from this folder.

```powershell shell-windows
New-Item -ItemType Directory -Force docker\windows | Out-Null
```

```text expected-result
```

### 3. Write the Dockerfile

> [!IMPORTANT]
>
> Skip this step if step 1 printed `True` and the file matches this one.

> [!WHY]
>
> The recipe starts from the image you downloaded on the last page, then downloads and installs each tool.
>
> Each tool has a fixed version, so every build gives the same image.

> [!NOTE]
>
> Save it with your editor.

```text source path=docker/windows/Dockerfile
# escape=`

# The image the book's tests run in: Windows Server Core with PowerShell 7,
# Git for Windows with Git Credential Manager, OpenSSH with the ssh-agent
# service, and the Visual C++ runtime.

FROM mcr.microsoft.com/windows/servercore:ltsc2025

ARG PWSH_VERSION=7.7.0
ARG GIT_TAG=v2.56.1.windows.2
ARG GIT_INSTALLER=Git-2.56.1.2-64-bit.exe
ARG OPENSSH_TAG=10.4.0.0p1-Preview

SHELL ["powershell", "-NoProfile", "-Command", "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue';"]

# Docker removes double quotes from a RUN line before PowerShell reads it,
# so every string below is in single quotes, and values go in with -f.

# The Visual C++ runtime, which the client and server need to start.
# Exit code 3010 means it installed and wants a restart, which is fine.
RUN Invoke-WebRequest https://aka.ms/vc14/vc_redist.x64.exe -OutFile $env:TEMP\vc_redist.x64.exe; `
    $p = Start-Process $env:TEMP\vc_redist.x64.exe -ArgumentList '/install', '/quiet', '/norestart' -Wait -PassThru; `
    if ($p.ExitCode -notin 0, 3010) { throw ('vc_redist.x64.exe exited with {0}' -f $p.ExitCode) }; `
    Remove-Item $env:TEMP\vc_redist.x64.exe

# PowerShell 7, unpacked from its ZIP.
RUN Invoke-WebRequest ('https://github.com/PowerShell/PowerShell/releases/download/v{0}/PowerShell-{0}-win-x64.zip' -f $env:PWSH_VERSION) -OutFile $env:TEMP\pwsh.zip; `
    Expand-Archive $env:TEMP\pwsh.zip -DestinationPath (Join-Path $env:ProgramFiles 'PowerShell\7'); `
    Remove-Item $env:TEMP\pwsh.zip

# Git for Windows, which installs Git Credential Manager too.
RUN Invoke-WebRequest ('https://github.com/git-for-windows/git/releases/download/{0}/{1}' -f $env:GIT_TAG, $env:GIT_INSTALLER) -OutFile $env:TEMP\git-installer.exe; `
    $p = Start-Process $env:TEMP\git-installer.exe -ArgumentList '/VERYSILENT', '/NORESTART', '/NOCANCEL', '/SP-', '/SUPPRESSMSGBOXES' -Wait -PassThru; `
    if ($p.ExitCode -ne 0) { throw ('{0} exited with {1}' -f $env:GIT_INSTALLER, $p.ExitCode) }; `
    Remove-Item $env:TEMP\git-installer.exe

# OpenSSH. install-sshd.ps1 sets up the ssh-agent service.
RUN Invoke-WebRequest ('https://github.com/PowerShell/Win32-OpenSSH/releases/download/{0}/OpenSSH-Win64.zip' -f $env:OPENSSH_TAG) -OutFile $env:TEMP\openssh.zip; `
    Expand-Archive $env:TEMP\openssh.zip -DestinationPath $env:ProgramFiles; `
    Rename-Item (Join-Path $env:ProgramFiles 'OpenSSH-Win64') OpenSSH; `
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $env:ProgramFiles 'OpenSSH\install-sshd.ps1'); `
    if ($LASTEXITCODE) { throw ('install-sshd.ps1 exited with {0}' -f $LASTEXITCODE) }; `
    Remove-Item $env:TEMP\openssh.zip

# Put PowerShell 7 and OpenSSH first on the PATH, so pwsh, ssh and ssh-add
# find these copies.
RUN $path = [Environment]::GetEnvironmentVariable('Path', 'Machine'); `
    $first = (Join-Path $env:ProgramFiles 'PowerShell\7'), (Join-Path $env:ProgramFiles 'OpenSSH'); `
    [Environment]::SetEnvironmentVariable('Path', (($first + $path) -join ';'), 'Machine')

# A container made from this image opens PowerShell 7.
CMD ["C:\\Program Files\\PowerShell\\7\\pwsh.exe"]
```

### 4. Check whether the image is built

> [!WHY]
>
> Building takes several minutes, so it is only done when the image is missing or the Dockerfile has changed.

```powershell shell-windows
docker image ls --format '{{.Repository}}:{{.Tag}}' wip-wip-test:ltsc2025
```

> [!NOTE]
>
> If it prints the image's name and you have not changed the Dockerfile since, go to step 7.
>
> If it prints nothing, or you changed the Dockerfile, go to step 5.

```text expected-result
```

### 5. Build the image

> [!IMPORTANT]
>
> Skip this step if step 4 printed the image's name and you have not changed the Dockerfile.

> [!WHY]
>
> Docker follows the recipe and saves the result as an image named `wip-wip-test:ltsc2025`.

> [!WARNING]
>
> This takes several minutes. Each step of the recipe downloads and installs a tool without printing anything while it does.
>
> Do not close the console until it prints `Successfully tagged wip-wip-test:ltsc2025`.
>
> If a step fails, the build stops and prints the error: report what it printed.

```powershell shell-windows
docker build --isolation=hyperv --tag wip-wip-test:ltsc2025 docker\windows
```

> [!NOTE]
>
> It shows each step of the recipe first, with IDs that vary. The last line is:

```text expected-result
Successfully built 2d89df812c37
Successfully tagged wip-wip-test:ltsc2025
```

### 6. Check the image is built

> [!IMPORTANT]
>
> Skip this step if you skipped step 5.

> [!WHY]
>
> This confirms the build finished.

```powershell shell-windows
docker image ls --format '{{.Repository}}:{{.Tag}}' wip-wip-test:ltsc2025
```

> [!WARNING]
>
> If it prints nothing, go back to step 5.

```text expected-result
wip-wip-test:ltsc2025
```

### 7. Check each tool

> [!WHY]
>
> This makes a throwaway container from the image and prints one line for each tool:
>
> 1. PowerShell 7's version;
> 2. Git's version;
> 3. `manager`, which means Git uses Git Credential Manager;
> 4. where `ssh` is, which must be the OpenSSH the recipe installed;
> 5. `Manual`, which means the `ssh-agent` service is there;
> 6. `True`, which means the Visual C++ runtime is there.

> [!WARNING]
>
> The container can take up to a minute to start, with nothing printed while it does.

```powershell shell-windows
docker run --rm --isolation=hyperv wip-wip-test:ltsc2025 pwsh -NoProfile -Command '$PSVersionTable.PSVersion.ToString(); git --version; git config --system credential.helper; (Get-Command ssh).Source; (Get-Service ssh-agent).StartType; Test-Path C:\Windows\System32\vcruntime140.dll'
```

> [!WARNING]
>
> If a line is missing or different, that tool did not install properly: check its part of the Dockerfile against step 3, then go back to step 5.

```text expected-result
7.7.0
git version 2.56.1.windows.2
manager
C:\Program Files\OpenSSH\ssh.exe
Manual
True
```

> [!NEXT]
>
> [6. Run A Book Test In A Container](06-run-a-book-test-in-a-container.md)
