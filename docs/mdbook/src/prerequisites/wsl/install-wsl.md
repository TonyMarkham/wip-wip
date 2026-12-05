# Install WSL

> [!PURPOSE]
>
> Install a current WSL, when
> [Check the WSL version](README.md#1-check-the-wsl-version) printed `FAIL`.

## Install

### 1. Install WSL

> [!WHY]
>
> `wsl --install` enables the Windows features WSL needs and installs the
> Ubuntu distro. Microsoft's
> [install guide](https://learn.microsoft.com/en-us/windows/wsl/install) says
> the machine must restart afterwards.

> [!ELEVATED]
>
> Open PowerShell as administrator: open the Start menu, type `PowerShell`,
> and choose **Run as administrator**.
>
> ```powershell shell-windows
> wsl.exe --install
> ```
>
> > [!EXPECTED]
> >
> > WSL installs, and asks you to restart the machine.

### 2. Restart and finish Ubuntu's setup

> [!WHY]
>
> The first start of a new distro asks for a Linux user name and password, and
> the POC installs the server into that user's home folder.

Restart Windows. Then open PowerShell, not as administrator, and start
Ubuntu:

```powershell shell-windows
wsl.exe
```

> [!EXPECTED]
>
> If Ubuntu has not been set up yet, it asks for a new Linux user name and
> password: create them. You then get a Linux shell prompt. Type `exit` to go
> back to PowerShell.

### 3. Check again

Run [Check the WSL version](README.md#1-check-the-wsl-version) again.

> [!WARNING]
>
> If it still prints `FAIL`, do [Update WSL](#4-update-wsl).

### 4. Update WSL

> [!WHY]
>
> Microsoft's
> [basic commands page](https://learn.microsoft.com/en-us/windows/wsl/basic-commands)
> says `wsl --update` updates WSL to the latest version.

```powershell shell-windows
wsl.exe --update
```

> [!EXPECTED]
>
> WSL updates to its latest version.

### 5. Check after updating

Run [Check the WSL version](README.md#1-check-the-wsl-version) again.
