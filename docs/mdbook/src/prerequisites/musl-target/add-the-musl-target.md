# Add the musl Target

> [!PURPOSE]
>
> Add the `x86_64-unknown-linux-musl` target, when
> [Check for the musl target and rust-lld](README.md#1-check-for-the-musl-target-and-rust-lld)
> printed `FAIL: the x86_64-unknown-linux-musl target is missing`.

## Add

### 1. Add the musl target

> [!WHY]
>
> This installs the Rust standard library for the target, together with the
> musl C library and start-up files that rustup ships for it, so the server
> links statically without a Linux C toolchain.

```powershell shell-windows
rustup target add x86_64-unknown-linux-musl
```

> [!EXPECTED]
>
> rustup downloads `rust-std` for `x86_64-unknown-linux-musl`.

### 2. Check again

Run
[Check for the musl target and rust-lld](README.md#1-check-for-the-musl-target-and-rust-lld)
again.
