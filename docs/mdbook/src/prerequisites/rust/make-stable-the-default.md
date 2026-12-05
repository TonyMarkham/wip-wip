# Make Stable the Default

> [!PURPOSE]
>
> Make stable the default toolchain, when
> [Check rustup and the default toolchain](README.md#1-check-rustup-and-the-default-toolchain)
> printed `FAIL: stable-x86_64-pc-windows-msvc is not the default toolchain`.

## Select

### 1. Make stable the default

> [!WHY]
>
> Cargo builds with the default toolchain, since the workspace does not pin
> one.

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

### 2. Check again

Run
[Check rustup and the default toolchain](README.md#1-check-rustup-and-the-default-toolchain)
again.
