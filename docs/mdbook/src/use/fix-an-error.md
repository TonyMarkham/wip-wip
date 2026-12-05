# Fix an Error

> [!PURPOSE]
>
> Fix the cause of an error the client printed in
> [Connect to a distro](README.md#2-connect-to-a-distro).

{{#include ../common/workspace-root.md}}

## Fix

### 1. Find the cause from the error's kind

The client prints an error on stderr and exits with a failure. Each error
starts with its kind in brackets and ends with the source location it was
raised at. Do what the table says.

> [!WARNING]
>
> | Error starts with | Cause | Do |
> | --- | --- | --- |
> | `[UnknownDistro Error]` | The name is not an installed distro. The message lists the installed ones. | [Distro](../prerequisites/distro/README.md). |
> | `[UnsupportedArch Error]` | `uname -m` in the distro is not `x86_64`. | [Distro](../prerequisites/distro/README.md). |
> | `[ServerBinary Error]` | `target\x86_64-unknown-linux-musl\release\wip-server` is missing. | [Build](../build/README.md). Do not use the command in the error: it has no `--config`, so it fails on Windows. |
> | `[Transport Error]` | A `wsl.exe` command failed, or the proxy could not be started or closed. | Read the message: it names the command and what it printed. |
> | `[Protocol Error]` | The request or response could not be sent, read or matched. | Read the server log: [Inspect](../inspect-stop-clean-up/README.md). |
> | `[Startup Error]` | Printed by the proxy: the server it started exited, or did not accept connections within 5 seconds. | Read the server log the message names. |

### 2. Connect again

Do [Connect to a distro](README.md#2-connect-to-a-distro) again.
