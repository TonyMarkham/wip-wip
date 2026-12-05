# musl Target

> [!PURPOSE]
>
> Check that the `x86_64-unknown-linux-musl` target and `rust-lld` are
> installed, so the server can be built on Windows.

The server is cross-compiled on Windows for `x86_64-unknown-linux-musl`, and
linked with `rust-lld`, which comes with rustup. No Linux C toolchain is
needed.

## Check

### 1. Check for the musl target and rust-lld

> [!WHY]
>
> `rust-lld` is the linker the server build uses, since the musl target's
> default linker, `cc`, does not exist on Windows.

> [!WARNING]
>
> - If it prints `FAIL: the x86_64-unknown-linux-musl target is missing`, do
>   [Add the musl Target](add-the-musl-target.md).
> - If it prints `FAIL: rust-lld is missing`, do
>   [Update the Toolchain](update-the-toolchain.md).

```powershell shell-windows
& {
    $Targets = rustup target list --installed
    $RustLld = Join-Path (rustc --print sysroot) 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
    if ($Targets -contains 'x86_64-unknown-linux-musl') {
        'PASS: the x86_64-unknown-linux-musl target is installed'
    } else {
        'FAIL: the x86_64-unknown-linux-musl target is missing'
    }
    if (Test-Path $RustLld) {
        'PASS: rust-lld is installed'
    } else {
        'FAIL: rust-lld is missing'
    }
}
```

```text expected-result
PASS: the x86_64-unknown-linux-musl target is installed
PASS: rust-lld is installed
```

> [!NEXT]
>
> [Build](../../build/README.md)
