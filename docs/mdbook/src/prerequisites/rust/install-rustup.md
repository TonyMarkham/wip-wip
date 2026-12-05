# Install rustup

> [!PURPOSE]
>
> Install rustup and the stable toolchain, when
> [Check rustup and the default toolchain](README.md#1-check-rustup-and-the-default-toolchain)
> printed `FAIL: rustup is not installed or not on PATH`.

## Install

### 1. Install rustup

> [!WHY]
>
> rustup installs and updates Rust toolchains and targets. The musl target
> this POC needs is added through it later.

> [!NOTE]
>
> rustup's
> [Windows MSVC page](https://rust-lang.github.io/rustup/installation/windows-msvc.html)
> says its installer offers to install the Visual Studio prerequisites when
> they are missing. [MSVC Build Tools](../msvc/README.md), the page before
> this one, installed them, so you can decline that offer if it appears.

```powershell shell-windows
winget install --id Rustlang.Rustup --exact --source winget
```

> [!EXPECTED]
>
> winget downloads and installs rustup.

### 2. Select the stable toolchain in a new window

> [!WHY]
>
> A PowerShell window only reads `PATH`, where rustup now is, when it opens.
> `rustup default stable` installs stable if it is missing and makes it the
> default, and `rustup update stable` brings it to the latest release.

Open a new PowerShell window, then run:

```powershell shell-windows
& {
    rustup default stable
    rustup update stable
}
```

> [!EXPECTED]
>
> rustup reports that the default toolchain is
> `stable-x86_64-pc-windows-msvc`, then that stable is up to date.

### 3. Check again

Run
[Check rustup and the default toolchain](README.md#1-check-rustup-and-the-default-toolchain)
again.
