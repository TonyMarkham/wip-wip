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
