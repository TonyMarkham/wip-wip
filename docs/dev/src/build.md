# Build

> [!PURPOSE]
>
> Build the client for Windows and the server for Linux, from the same commit.

Every command on this page runs in PowerShell, at the repo root.

> [!IMPORTANT]
>
> The client only accepts a server whose version matches its own, and the
> version includes the commit hash. So build both from the same commit, and
> after every commit, checkout or pull, build the server again.
> [When A Run Fails](run/when-a-run-fails.md) shows the error you get when you
> don't.

### 1. Build the client

> [!WHY]
>
> The client is built for Windows, into `target\debug\wip-wip.exe`.
> [Run The Client](run/run-the-client.md) builds it as well, but building it
> here first shows that the Windows tools from
> [Install The Tools](install-tools.md) work.

```powershell shell-windows
cargo build -p wip-wip
```

> [!WARNING]
>
> If it fails with ``linker `link.exe` not found``, the
> [Visual Studio C++ build tools](install-tools.md#2-visual-studio-c-build-tools)
> are missing.

> [!NOTE]
>
> cargo first prints a `Compiling` line for each crate, and the time varies.

```text expected-result
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.84s
```

### 2. Build the server

> [!WHY]
>
> The server is built for Linux, in release mode, into
> `target\x86_64-unknown-linux-musl\release\wip-wip-server`. That is the path
> `binary` in `wip-wip.toml` gives, so the client finds it there.

```powershell shell-windows
cargo build --release --target x86_64-unknown-linux-musl -p wip-wip-server
```

> [!WARNING]
>
> If it fails with ``error[E0463]: can't find crate for `core` `` and the note
> ``the `x86_64-unknown-linux-musl` target may not be installed``, install
> [Rust's Linux target](install-tools.md#4-rusts-linux-target) and build
> again.

```text expected-result
    Finished `release` profile [optimized] target(s) in 0.30s
```

Check that the server is where the client looks for it:

```powershell shell-windows
Test-Path target\x86_64-unknown-linux-musl\release\wip-wip-server
```

```text expected-result
True
```

> [!NEXT]
>
> [Run](run/README.md)
