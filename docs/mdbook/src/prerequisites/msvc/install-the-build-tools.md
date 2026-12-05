# Install the Build Tools

> [!PURPOSE]
>
> Install the Visual Studio Build Tools with the C++ workload, when
> [Check for the C++ build tools](README.md#1-check-for-the-c-build-tools)
> printed `FAIL`.

## Install

### 1. Install the Build Tools with the C++ workload

> [!WHY]
>
> The Build Tools are the compilers and linker without the Visual Studio IDE.
> The `Microsoft.VisualStudio.Workload.VCTools` workload is **Desktop
> development with C++**, and `--includeRecommended` adds the Windows SDK
> with it.

> [!TIP]
>
> If Visual Studio is already installed without the C++ tools, you can
> instead open **Visual Studio Installer**, choose **Modify** on that install,
> tick **Desktop development with C++** and choose **Modify**.

> [!ELEVATED]
>
> The installer asks for administrator approval. Give it.
>
> ```powershell shell-windows
> winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --source winget --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
> ```
>
> > [!EXPECTED]
> >
> > winget downloads the Build Tools and installs them without opening the
> > installer's window. This takes several minutes.

### 2. Check again

Run [Check for the C++ build tools](README.md#1-check-for-the-c-build-tools)
again.
