# Open a Shell in the Distro

> [!PURPOSE]
>
> Open a shell in the distro you connected to, in the workspace root, for the
> Linux blocks on the page that linked here.

{{#include ../common/workspace-root.md}}

## Open

### 1. Open a shell in the distro

> [!WHY]
>
> Run from the workspace root, `wsl.exe` opens the distro's shell in the same
> folder, seen from the distro under `/mnt/`. The Linux blocks find the server
> binary in `target/` from there.

Type `wsl.exe --distribution`, a space, and the distro's name from the line
you ran in [Connect to a distro](../use/README.md#2-connect-to-a-distro), then
press Enter.

> [!EXPECTED]
>
> A Linux shell prompt in the workspace root, under `/mnt/`.
