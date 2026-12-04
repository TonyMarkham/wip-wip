# 1. Windows Features

> [!PURPOSE]
>
> Checks your PC can run the test containers, and switches on the two Windows features they need, Hyper-V and Containers, if either is off.

### 1. Check your Windows version

> [!WHY]
>
> The test containers only run on Windows 11 version 24H2 or newer. Checking now saves you installing everything only to find it cannot run.

```powershell shell-windows
(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').DisplayVersion
```

> [!NOTE]
>
> `24H2` or anything newer, such as `25H2`, is fine.

> [!WARNING]
>
> If it prints an older version, such as `23H2` or `22H2`, stop here: update Windows in **Settings → Windows Update**, then start this page again.

```text expected-result
24H2
```

### 2. Check whether Hyper-V is already running

> [!WHY]
>
> Each test container runs inside its own small virtual machine, and Windows needs Hyper-V running to make one.
>
> If Hyper-V is already running, your PC is ready for it, and step 3 can be skipped.

```powershell shell-windows
(Get-CimInstance Win32_ComputerSystem).HypervisorPresent
```

> [!NOTE]
>
> If it prints `True`, Hyper-V is running: go to step 4.
>
> If it prints `False`, go to step 3.

```text expected-result
True
```

### 3. Check virtualization is switched on

> [!IMPORTANT]
>
> Skip this step if step 2 printed `True`.

> [!WHY]
>
> Hyper-V needs a feature of your processor called virtualization. It is switched on or off in your PC's BIOS or UEFI settings, not in Windows.

```powershell shell-windows
(Get-CimInstance Win32_Processor | Select-Object -First 1).VirtualizationFirmwareEnabled
```

> [!WARNING]
>
> If it prints `False`, stop here and switch virtualization on:
>
> 1. Restart into your PC's BIOS or UEFI settings. The key to press while it starts depends on the maker, often `F2`, `F10` or `Del`; or use **Settings → System → Recovery → Advanced startup**.
> 2. Find the setting called **Intel Virtualization Technology** (or **VT-x**) on an Intel PC, or **SVM Mode** (or **AMD-V**) on an AMD PC, and switch it on.
> 3. Save, start Windows, and start this page again.
>
> If this Windows itself runs in a virtual machine, its host must pass virtualization through to it instead.

```text expected-result __unverified__
True
```

### 4. Check Hyper-V and Containers

> [!WHY]
>
> Windows comes with both features switched off. Docker needs both to run Windows containers.

```powershell shell-windows
Get-CimInstance Win32_OptionalFeature -Filter "Name = 'Microsoft-Hyper-V' OR Name = 'Containers'" | Sort-Object Name | ForEach-Object { '{0}: {1}' -f $_.Name, $(switch ($_.InstallState) { 1 { 'Enabled' } 2 { 'Disabled' } default { "InstallState $_" } }) }
```

> [!NOTE]
>
> If both lines say `Enabled`, this page is done: go to [2. Docker Desktop](02-docker-desktop.md).
>
> If `Microsoft-Hyper-V: Disabled`, go to step 5.
>
> If only `Containers: Disabled`, go to step 6.

> [!WARNING]
>
> If there is no `Microsoft-Hyper-V` line, your edition of Windows has no Hyper-V, such as Windows 11 Home: stop here. These pages need Windows 11 Pro, Enterprise or Education.
>
> If a line says `InstallState` and a number, stop here and report what it printed.

```text expected-result
Containers: Disabled
Microsoft-Hyper-V: Disabled
```

### 5. Switch on Hyper-V

> [!IMPORTANT]
>
> Skip this step if step 4 printed `Microsoft-Hyper-V: Enabled`.

> [!WHY]
>
> This switches Hyper-V on. It takes effect after the restart in step 7.

> [!WARNING]
>
> This can take several minutes, and the progress bar can sit still for a long time. Do not close the console or press a key until it prints `The operation completed successfully.`
>
> If it prints `Error:`, stop here and report what it printed.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator** and approve the prompt.
>
> ```powershell shell-windows
> dism.exe /Online /Enable-Feature /FeatureName:Microsoft-Hyper-V /All /NoRestart
> ```
>
> > [!NOTE]
> >
> > The version numbers depend on your Windows.
>
> ```text expected-result
>
> Deployment Image Servicing and Management tool
> Version: 10.0.26100.1
>
> Image Version: 10.0.26100.1
>
> Enabling feature(s)
> [==========================100.0%==========================]
> The operation completed successfully.
> Restart Windows to complete this operation.
> ```

### 6. Switch on Containers

> [!IMPORTANT]
>
> Skip this step if step 4 printed `Containers: Enabled`.

> [!WHY]
>
> This switches Containers on. It takes effect after the restart in step 7.

> [!WARNING]
>
> This can take several minutes, and the progress bar can sit still for a long time. Do not close the console or press a key until it prints `The operation completed successfully.`
>
> If it prints `Error:`, stop here and report what it printed.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Use the console you opened with **Run as administrator** in step 5, or open a new one and approve the prompt.
>
> ```powershell shell-windows
> dism.exe /Online /Enable-Feature /FeatureName:Containers /All /NoRestart
> ```
>
> > [!NOTE]
> >
> > The version numbers depend on your Windows.
>
> ```text expected-result
>
> Deployment Image Servicing and Management tool
> Version: 10.0.26100.1
>
> Image Version: 10.0.26100.1
>
> Enabling feature(s)
> [==========================100.0%==========================]
> The operation completed successfully.
> Restart Windows to complete this operation.
> ```

### 7. Restart Windows

> [!IMPORTANT]
>
> Skip this step if you skipped steps 5 and 6.

> [!WHY]
>
> Hyper-V and Containers only start working after a restart.

> [!NOTE]
>
> Close the console you opened with **Run as administrator** first.

> [!WARNING]
>
> This restarts your PC at once. Save your work and close every other app first.
>
> Windows can restart more than once and show "Working on features" for several minutes. Do not switch the PC off while it does.

```powershell shell-windows
Restart-Computer
```

```text expected-result
```

### 8. Check Hyper-V and Containers again

> [!IMPORTANT]
>
> Skip this step if you skipped step 7.

> [!WHY]
>
> This confirms the restart finished switching both features on.

> [!NOTE]
>
> Sign in, then open a new PowerShell 7 console.

```powershell shell-windows
Get-CimInstance Win32_OptionalFeature -Filter "Name = 'Microsoft-Hyper-V' OR Name = 'Containers'" | Sort-Object Name | ForEach-Object { '{0}: {1}' -f $_.Name, $(switch ($_.InstallState) { 1 { 'Enabled' } 2 { 'Disabled' } default { "InstallState $_" } }) }
```

> [!WARNING]
>
> If either line says `Disabled`, go back to step 5 for Hyper-V or step 6 for Containers.

```text expected-result
Containers: Enabled
Microsoft-Hyper-V: Enabled
```

### 9. Check Hyper-V is running

> [!IMPORTANT]
>
> Skip this step if you skipped step 7.

> [!WHY]
>
> Hyper-V must be running, not just switched on, for the containers to start.

```powershell shell-windows
(Get-CimInstance Win32_ComputerSystem).HypervisorPresent
```

> [!WARNING]
>
> If it prints `False`, go back to step 3: Hyper-V is switched on but could not start, which happens when virtualization is off in your PC's settings.

```text expected-result
True
```

> [!NEXT]
>
> [2. Docker Desktop](02-docker-desktop.md)
