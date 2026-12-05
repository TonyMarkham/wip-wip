# MSVC Build Tools

> [!PURPOSE]
>
> Check that Microsoft's C++ build tools are installed, so Rust can link
> `wip-client`.

Rust's default Windows target, `x86_64-pc-windows-msvc`, links with
Microsoft's linker and the Windows SDK libraries. They come with Visual Studio
or the Visual Studio Build Tools, in the **Desktop development with C++**
workload.

## Check

### 1. Check for the C++ build tools

> [!WHY]
>
> `vswhere.exe` comes with the Visual Studio Installer. `-products *` includes
> the Build Tools, and `-requires` keeps only installs that have the x64 C++
> build tools.

> [!WARNING]
>
> If it prints `FAIL: no Visual Studio install has the MSVC C++ build tools`,
> do [Install the Build Tools](install-the-build-tools.md).

```powershell shell-windows
& {
    $VsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    $VsName = if (Test-Path $VsWhere) {
        & $VsWhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property displayName
    }
    if ($VsName) {
        "PASS: $VsName has the MSVC C++ build tools"
    } else {
        'FAIL: no Visual Studio install has the MSVC C++ build tools'
    }
}
```

> [!NOTE]
>
> It names your install, such as `Visual Studio Build Tools 2022`.

```text expected-result
PASS: Visual Studio Community 2022 has the MSVC C++ build tools
```

> [!NEXT]
>
> [Rust](../rust/README.md)
