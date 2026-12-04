# Windows

> [!PURPOSE]
>
> These pages take a Windows 11 Pro, Enterprise or Education PC from nothing to running a book test inside a throwaway container.
>
> Work through them in order. Each step checks before it changes anything, and says where to go if its work is already done.
>
> Run every command in an ordinary PowerShell 7 console, not one opened with **Run as administrator**, unless a step says otherwise.
>
> A result with a marching red border was worked out, not captured from a run.
>
> When the step did what it should, replace the block's contents with exactly what the run printed and remove `__unverified__` from its fence, in the same edit, or report what the run printed.
>
> When the step failed, leave the block as it is and report the failure.

## Pages

| Page | What it does |
| --- | --- |
| [1. Windows Features](01-windows-features.md) | Checks your Windows is new enough, and switches on Hyper-V and Containers. |
| [2. Docker Desktop](02-docker-desktop.md) | Installs Docker Desktop, gives your account permission to use it, and starts it. |
| [3. Windows Containers](03-windows-containers.md) | Makes sure Docker runs Windows containers, each in its own small virtual machine. |
| [4. Base Image](04-base-image.md) | Downloads the Windows image the test image is built on, and runs it once. |
| [5. Test Image](05-test-image.md) | Builds an image with the tools the tests use: PowerShell 7, Git, Git Credential Manager and OpenSSH. |
| [6. Run A Book Test In A Container](06-run-a-book-test-in-a-container.md) | Runs [Manual Testing 03.1](../../manual-testing/03-ssh-agent/01-name-a-stopped-agent.md) inside a throwaway container, then removes the container. |

> [!NEXT]
>
> [1. Windows Features](01-windows-features.md)
