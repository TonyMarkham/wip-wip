# Build

> [!PURPOSE]
>
> Open PowerShell in the workspace root, and build `wip-client` for Windows
> and `wip-server` for Linux.

The workspace root is the folder that holds `docs` and `Cargo.toml`. This book
is in its `docs\mdbook` folder. From this page on, every command runs from the
workspace root, and the client and server run from `target` inside it.

> [!IMPORTANT]
>
> The client finds the server binary through the workspace path it was built
> in. Keep the workspace where it is once you have built it.

## Build

### 1. Open PowerShell in the workspace root

Open PowerShell. Type `Set-Location`, a space, and the full path of the
workspace root inside single quotes (`'`), then press Enter. The quotes keep a
path that has spaces in one piece. Your prompt then shows that path.

### 2. Check the workspace root

> [!WHY]
>
> The builds need the workspace's `Cargo.toml` and the POC crates in the
> current folder.

> [!WARNING]
>
> If it prints `FAIL: this folder is not the workspace root`, PowerShell is in
> another folder. Do
> [Open PowerShell in the workspace root](#1-open-powershell-in-the-workspace-root)
> again, then run this check again.

```powershell shell-windows
& {
    $Files = '.\Cargo.toml', '.\crates\wip-client\Cargo.toml', '.\crates\wip-server\Cargo.toml'
    if ((Test-Path $Files) -contains $false) {
        'FAIL: this folder is not the workspace root'
    } else {
        'PASS: this folder is the workspace root'
    }
}
```

```text expected-result
PASS: this folder is the workspace root
```

### 3. Build the client

> [!WHY]
>
> `--release` puts the exe in `target\release\`, where the rest of this book
> runs it from. `-p wip-client` builds only the client and the crates it
> uses.

```powershell shell-windows
cargo build --release -p wip-client
```

> [!EXPECTED]
>
> Cargo compiles the crates and ends with a `Finished` line for the
> `release` profile.

### 4. Build the server

> [!WHY]
>
> `--target x86_64-unknown-linux-musl` builds a statically linked Linux
> binary. The `--config` is needed because this target's default linker,
> `cc`, does not exist on Windows; `rust-lld`, which comes with rustup, links
> it instead.

```powershell shell-windows
cargo build --release --target x86_64-unknown-linux-musl -p wip-server --config "target.x86_64-unknown-linux-musl.linker='rust-lld'"
```

> [!EXPECTED]
>
> Cargo compiles the crates for `x86_64-unknown-linux-musl` and ends with a
> `Finished` line for the `release` profile.

### 5. Check the builds

> [!WHY]
>
> The client runs from `target\release\`, and reads the server from
> `target\x86_64-unknown-linux-musl\release\` to install it into the distro.

> [!WARNING]
>
> If a line prints `FAIL`, do [Fix a Failed Build](fix-a-failed-build.md).

```powershell shell-windows
& {
    if (Test-Path .\target\release\wip-client.exe) {
        'PASS: the client is built'
    } else {
        'FAIL: the client is not built'
    }
    if (Test-Path .\target\x86_64-unknown-linux-musl\release\wip-server) {
        'PASS: the server is built'
    } else {
        'FAIL: the server is not built'
    }
}
```

```text expected-result
PASS: the client is built
PASS: the server is built
```

> [!NEXT]
>
> [Use](../use/README.md)
