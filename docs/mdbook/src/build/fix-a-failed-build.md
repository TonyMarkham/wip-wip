# Fix a Failed Build

> [!PURPOSE]
>
> Fix a build, when [Check the builds](README.md#5-check-the-builds) printed
> `FAIL`.

{{#include ../common/workspace-root.md}}

## Fix

### 1. Find the cause in the build's output

Find the error in the output of the build that failed, and do what the table
says.

> [!WARNING]
>
> | The build's error contains | Cause | Do |
> | --- | --- | --- |
> | ``linker `link.exe` not found`` | The MSVC build tools are missing. | [MSVC Build Tools](../prerequisites/msvc/README.md). |
> | ``linker `cc` not found`` | The server was built without `--config`. | Run [Build the server](README.md#4-build-the-server) exactly as written. |
> | `target may not be installed` | The musl target is missing. | [musl Target](../prerequisites/musl-target/README.md). |
> | Anything about an unknown or unstable feature | The toolchain is too old. | `rustup update stable`. |

### 2. Build again and check

Run the build that failed again, [Build the client](README.md#3-build-the-client)
or [Build the server](README.md#4-build-the-server), then run
[Check the builds](README.md#5-check-the-builds).
