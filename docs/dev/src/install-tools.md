# Install The Tools

> [!PURPOSE]
>
> Install everything needed to build both programs on Windows.

Every command on this page runs in PowerShell. Go through the steps in order.
Each tool starts with a check: install the tool only if the check fails.

### 1. Git

> [!WHY]
>
> Each program's version is its package version plus the current commit's
> short hash, such as `0.1.0+534b041`, and the build asks Git for that hash.
> The client uses it to tell whether the server in the distro is the one it
> was built with. Without Git, both programs build anyway, but report
> `0.1.0+unknown`.

#### Check

```powershell shell-windows
git --version
```

> [!WARNING]
>
> If it says `git` is not recognized, install it below.

> [!NOTE]
>
> Any version will do; yours will differ.

```text expected-result
git version 2.54.0.windows.1
```

#### Install

> [!NOTE]
>
> After it installs, open a new PowerShell window: the one you have does not
> see `git` yet.

```powershell shell-windows
winget install -e --id Git.Git
```

> [!EXPECTED]
>
> In the new window, the check above prints a Git version.

### 2. Visual Studio C++ build tools

> [!WHY]
>
> Rust on Windows links programs with Microsoft's linker, and `ring`, the
> crypto library under the client's SSH library, compiles C code with
> Microsoft's C compiler. Both come with Visual Studio's C++ tools. Any Visual
> Studio that has them passes the check, including the full editor.

#### Check

```powershell shell-windows
& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property displayName
```

> [!WARNING]
>
> If it prints nothing, or says the path is not recognized, install the tools
> below.

> [!NOTE]
>
> It prints the name of each Visual Studio product that has the C++ tools, so
> yours may differ.

```text expected-result
Visual Studio Community 2022
```

#### Install

This installs the command-line build tools only, without the editor. It is a
large download.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > The installer asks for administrator rights itself, through a User
> > Account Control prompt: accept it. The PowerShell window it runs from
> > needs no administrator rights.
>
> ```powershell shell-windows
> winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
> ```
>
> > [!EXPECTED]
> >
> > The check above prints the name of the build tools.

### 3. Rust

> [!WHY]
>
> rustup installs and updates Rust and its build tool, cargo. The workspace
> sets `rust-version = "1.100"` in `Cargo.toml`, so cargo refuses to build it
> with an older Rust.

#### Check

```powershell shell-windows
rustc --version
```

> [!WARNING]
>
> If the version is older than `1.100.0`, update below. If it says `rustc` is
> not recognized, install below. If it says rustup has no default toolchain
> configured, rustup is installed but Rust isn't: run
> `rustup default stable`.

> [!NOTE]
>
> Any version from `1.100.0` up will do; the hash and date vary.

```text expected-result
rustc 1.100.0 (0ef1bc386 2026-11-09)
```

#### Update

```powershell shell-windows
rustup update
```

> [!EXPECTED]
>
> The check above prints `1.100.0` or newer.

#### Install

> [!NOTE]
>
> After it installs, open a new PowerShell window: the one you have does not
> see `rustc` and `cargo` yet.

```powershell shell-windows
winget install -e --id Rustlang.Rustup
```

> [!EXPECTED]
>
> In the new window, the check above prints `1.100.0` or newer.

### 4. Rust's Linux target

> [!WHY]
>
> The server runs in the distro, so it is built as a Linux program. The musl
> target makes it self-contained: it needs nothing installed in the distro.
> `.cargo\config.toml` has Rust link it with `rust-lld`, the linker that comes
> with Rust, so no Linux toolchain is needed on Windows. That works because
> nothing in the server compiles C code; a C dependency would need a C compiler
> for Linux as well. Without the target, the server build fails with
> ``can't find crate for `core` ``.

#### Check

```powershell shell-windows
rustup target list --installed
```

> [!WARNING]
>
> If `x86_64-unknown-linux-musl` is not in the list, install it below.

> [!EXPECTED]
>
> The list includes `x86_64-unknown-linux-musl`, among any other installed
> targets.

#### Install

```powershell shell-windows
rustup target add x86_64-unknown-linux-musl
```

> [!EXPECTED]
>
> The check above lists `x86_64-unknown-linux-musl`.

> [!NEXT]
>
> [Set Up The Distro](setup.md)
