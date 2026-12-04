# 3. Windows Containers

> [!PURPOSE]
>
> Makes sure Docker runs Windows containers, and checks that each container gets its own small virtual machine.

### 1. Check which kind of containers Docker runs

> [!WHY]
>
> Docker Desktop runs either Linux containers or Windows containers, one kind at a time. The tests need Windows containers.

```powershell shell-windows
docker version --format '{{.Server.Os}}'
```

> [!NOTE]
>
> If it prints `windows`, go to step 4.
>
> If it prints `linux`, go to step 2.

> [!WARNING]
>
> If it prints an error, Docker Desktop is not running: go back to [2. Docker Desktop](02-docker-desktop.md) step 7.

```text expected-result
windows
```

### 2. Switch to Windows containers

> [!IMPORTANT]
>
> Skip this step if step 1 printed `windows`.

> [!WHY]
>
> Everything on the next pages is a Windows container.

> [!NOTE]
>
> Any Linux containers and images you already have are kept, and come back if you switch to Linux containers again.

> [!WARNING]
>
> Docker restarts, which takes a minute or more, and the command prints nothing while it does. Do not close the console until it finishes.
>
> If it prints an error, switch from the Docker Desktop icon by the clock instead: right-click it and choose **Switch to Windows containers**.

```powershell shell-windows
docker desktop engine use windows
```

```text expected-result __unverified__
```

### 3. Check Docker runs Windows containers

> [!IMPORTANT]
>
> Skip this step if step 1 printed `windows`.

> [!WHY]
>
> This confirms the switch worked.

```powershell shell-windows
docker version --format '{{.Server.Os}}'
```

> [!WARNING]
>
> If it prints an error starting `error during connect`, Docker is still restarting: wait a minute and run this step again.
>
> If it prints `linux`, go back to step 2.

```text expected-result __unverified__
windows
```

### 4. Check each container gets its own virtual machine

> [!WHY]
>
> With Hyper-V isolation, each container runs in its own small virtual machine, so a test can stop services or delete files inside it without touching your PC.
>
> It is Docker's normal setting on Windows 11, and the next pages ask for it every time anyway. This check shows what Docker does when a command does not ask.

```powershell shell-windows
docker info --format '{{.Isolation}}'
```

> [!NOTE]
>
> If it prints `process`, Docker's setting has been changed. The next pages still work, because they ask for Hyper-V isolation themselves.

```text expected-result
hyperv
```

> [!NEXT]
>
> [4. Base Image](04-base-image.md)
