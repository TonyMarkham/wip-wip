# Prerequisites

> [!PURPOSE]
>
> Get a Windows machine to the point where it can build `wip-client` and
> `wip-server` and run the client against a WSL distro.

Work through the pages in order. Each page has one check, which runs in
PowerShell in any folder. On `PASS`, go to the next page. On `FAIL`, the
warning before the check links the page that fixes it: do that page's steps,
and its last step runs the check again.

| Page | Checks for | Needed for |
| --- | --- | --- |
| [Windows](windows/README.md) | Windows 10 build 19041 or later, or Windows 11. | Everything. |
| [WSL](wsl/README.md) | A current WSL. | Running the server. |
| [Distro](distro/README.md) | A default distro that runs under WSL 2 on `x86_64`. | Running the server. |
| [MSVC Build Tools](msvc/README.md) | Microsoft's C++ build tools. | Building the client. |
| [Rust](rust/README.md) | rustup, with stable as the default toolchain. | Building. |
| [musl Target](musl-target/README.md) | The `x86_64-unknown-linux-musl` target and `rust-lld`. | Building the server. |

> [!WHY]
>
> The order matters: Distro needs WSL, rustup's installer looks for the MSVC
> build tools, and the musl target is added through rustup.

Nothing else needs installing. `wip-proto` compiles its `.proto` files with
protox, a Rust crate, so no `protoc` is needed, and the server links with
`rust-lld`, which comes with rustup, so no Linux C toolchain is needed.

> [!NEXT]
>
> [Windows](windows/README.md)
