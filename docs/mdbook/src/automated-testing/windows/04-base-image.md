# 4. Base Image

> [!PURPOSE]
>
> Downloads `mcr.microsoft.com/windows/servercore:ltsc2025`, a cut-down Windows that the test image is built on, and runs it once to prove your PC can run Windows containers.

### 1. Check whether the image is downloaded

> [!WHY]
>
> An image is the starting point every container is made from. This one is several gigabytes, so it is only downloaded if it is missing.

```powershell shell-windows
docker image ls --format '{{.Repository}}:{{.Tag}}' mcr.microsoft.com/windows/servercore:ltsc2025
```

> [!NOTE]
>
> If it prints the image's name, go to step 4.
>
> If it prints nothing, go to step 2.

```text expected-result
```

### 2. Download the image

> [!IMPORTANT]
>
> Skip this step if step 1 printed the image's name.

> [!WHY]
>
> The test image on the next page starts from this one.

> [!NOTE]
>
> It needs about 10 GB free on `C:`.

> [!WARNING]
>
> The download is several gigabytes. When every line says `Download complete`, Docker unpacks it, which can take many minutes with nothing on screen changing. Do not close the console until it prints the image's name.
>
> If it fails part-way, run it again: it carries on from where it stopped.

```powershell shell-windows
docker pull mcr.microsoft.com/windows/servercore:ltsc2025
```

> [!NOTE]
>
> It shows a line for each part it downloads first, and those vary. The last two lines are:

```text expected-result
ltsc2025: Pulling from windows/servercore
97e96e9cbeb1: Pull complete
58c9250def60: Pull complete
Digest: sha256:a43c2d41a3d6e940dec865731e2f5db5c3e03f705f5300ef0b5817d3e01ecfb1
Status: Downloaded newer image for mcr.microsoft.com/windows/servercore:ltsc2025
mcr.microsoft.com/windows/servercore:ltsc2025
```

### 3. Check the image is downloaded

> [!IMPORTANT]
>
> Skip this step if step 1 printed the image's name.

> [!WHY]
>
> This confirms the download finished.

```powershell shell-windows
docker image ls --format '{{.Repository}}:{{.Tag}}' mcr.microsoft.com/windows/servercore:ltsc2025
```

> [!WARNING]
>
> If it prints nothing, go back to step 2.

```text expected-result
mcr.microsoft.com/windows/servercore:ltsc2025
```

### 4. Run the image once

> [!WHY]
>
> This makes a container from the image, in its own small virtual machine, prints its Windows version, and removes the container again.
>
> It proves your PC can run Windows containers before anything is built on top.

> [!WARNING]
>
> The first container can take up to a minute to start, with nothing printed while it does.
>
> If it prints an error about the operating system version, your Windows is too old: go back to [1. Windows Features](01-windows-features.md) step 1.
>
> If it prints an error about Hyper-V or virtualization, go back to [1. Windows Features](01-windows-features.md) step 8.

```powershell shell-windows
docker run --rm --isolation=hyperv mcr.microsoft.com/windows/servercore:ltsc2025 cmd /c ver
```

> [!NOTE]
>
> The last number changes as Microsoft updates the image.

```text expected-result

Microsoft Windows [Version 10.0.26100.4652]
```

> [!NEXT]
>
> [5. Test Image](05-test-image.md)
