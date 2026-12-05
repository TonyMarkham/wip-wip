# Rust

> [!PURPOSE]
>
> Check that rustup is installed, with stable as the default toolchain.

The workspace uses Rust edition 2024 and has no `rust-toolchain.toml`, so it
builds with whatever toolchain rustup makes the default.

## Check

### 1. Check rustup and the default toolchain

> [!WARNING]
>
> - If it prints `FAIL: rustup is not installed or not on PATH`, do
>   [Install rustup](install-rustup.md).
> - If it prints
>   `FAIL: stable-x86_64-pc-windows-msvc is not the default toolchain`, do
>   [Make Stable the Default](make-stable-the-default.md).

```powershell shell-windows
& {
    if (Get-Command rustup -ErrorAction SilentlyContinue) {
        $Toolchain = rustup default
        $Toolchain
        cargo --version
        if ($Toolchain -like 'stable-x86_64-pc-windows-msvc*') {
            'PASS: stable-x86_64-pc-windows-msvc is the default toolchain'
        } else {
            'FAIL: stable-x86_64-pc-windows-msvc is not the default toolchain'
        }
    } else {
        'FAIL: rustup is not installed or not on PATH'
    }
}
```

> [!NOTE]
>
> Your cargo version will differ.

```text expected-result
stable-x86_64-pc-windows-msvc (default)
cargo 1.100.0 (3acc79c0c 2026-11-05)
PASS: stable-x86_64-pc-windows-msvc is the default toolchain
```

> [!NEXT]
>
> [musl Target](../musl-target/README.md)
