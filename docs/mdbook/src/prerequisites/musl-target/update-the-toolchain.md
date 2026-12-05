# Update the Toolchain

> [!PURPOSE]
>
> Update the stable toolchain, when
> [Check for the musl target and rust-lld](README.md#1-check-for-the-musl-target-and-rust-lld)
> printed `FAIL: rust-lld is missing`.

## Update

### 1. Update the toolchain

> [!WHY]
>
> `rust-lld` is part of the toolchain itself, so a missing one means the
> toolchain is incomplete. Updating it reinstalls what is missing.

```powershell shell-windows
rustup update stable
```

> [!EXPECTED]
>
> rustup updates stable, or says it is unchanged.

### 2. Check again

Run
[Check for the musl target and rust-lld](README.md#1-check-for-the-musl-target-and-rust-lld)
again.
