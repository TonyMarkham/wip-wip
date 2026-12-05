# Developing on Windows

Install the tools needed to build this repo on Windows, then build it.

This repo has two programs: `wip-wip`, a command-line client that runs on
Windows, and `wip-wip-server`, a small server that the client copies into a
WSL distro and runs there. Both are built on Windows with Rust. The server
is built as a Linux program, which needs one extra Rust component.

## 1. Install the tools

Go through the tools in order, in PowerShell. For each one, run the check
first. Only run the install command if the check shows it is missing.

### Git

For cloning the repo. The build also asks Git for the current commit hash,
which goes into each program's version number.

Check:

```powershell
git --version
```

If it prints a version, such as `git version 2.47.0.windows.1`, Git is
installed. Go to the next tool.

If it says `git` is not recognized, install it:

```powershell
winget install -e --id Git.Git
```

Then close the terminal and open a new one, so it can find `git`.

### Visual Studio C++ build tools

Rust on Windows uses Microsoft's linker, and the client's SSH library
compiles some C code. Any Visual Studio 2022 install that includes the C++
tools will do, including the full Visual Studio editor.

Check:

```powershell
& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property displayName
```

If it prints a name, such as `Visual Studio Community 2022`, the C++ tools
are installed. Go to the next tool.

If it prints nothing, or says the path is not recognized, install the
command-line build tools. They don't include the editor. It is a large
download and asks for administrator rights.

```powershell
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

### Rust

rustup installs and updates Rust and its build tool, cargo.

Check:

```powershell
rustc --version
```

If it prints `rustc 1.100.0` or newer, Rust is installed. Go to the next
tool.

If it prints an older version, update it:

```powershell
rustup update
```

If it says `rustc` is not recognized, install rustup:

```powershell
winget install -e --id Rustlang.Rustup
```

Then close the terminal and open a new one, so it can find `rustc` and
`cargo`.

### Rust's Linux target

Lets Rust build the server as a self-contained Linux program (musl) that
needs nothing installed in the distro. Rust links it with `rust-lld`, the
linker that comes with Rust, as set in `.cargo\config.toml`. No other
linker or Linux toolchain is needed.

Check:

```powershell
rustup target list --installed
```

If the list includes `x86_64-unknown-linux-musl`, the target is installed.

If it is not in the list, install it:

```powershell
rustup target add x86_64-unknown-linux-musl
```

## 2. Build

Run these from the repo root.

The client, for Windows. The program ends up in `target\debug\wip-wip.exe`.

```powershell
cargo build -p wip-wip
```

The server, for Linux. The program ends up in
`target\x86_64-unknown-linux-musl\release\wip-wip-server`, which is where
`wip-wip.toml` tells the client to find it.

```powershell
cargo build --release --target x86_64-unknown-linux-musl -p wip-wip-server
```

Build both from the same commit. Each program's version includes the commit
hash, and the client only accepts a server whose version matches its own.

## 3. Run

Running against a distro first needs the one-time setup in
[docs/windows.md](docs/windows.md) and [docs/wsl.md](docs/wsl.md): an SSH
key, sshd in the distro, and the settings in `wip-wip.toml`.

This builds the client if needed, then runs it against the distro `Ubuntu`.
It copies the server into the distro, starts it, and prints its health. Run
it from the repo root, where the client reads `wip-wip.toml`.

```powershell
cargo run -p wip-wip -- wsl Ubuntu
```
