# Rebuild

> [!PURPOSE]
>
> Rebuild after changing the code.

{{#include ../common/workspace-root.md}}

## Rebuild

### 1. Rebuild what changed

Run the build that matches what changed:
[Build the client](README.md#3-build-the-client) for `wip-client`,
`wip-transport` or `wip-proto`, and
[Build the server](README.md#4-build-the-server) for `wip-server`,
`wip-proxy` or `wip-proto`.

> [!NOTE]
>
> A rebuilt server has a new hash, so the next `connect` installs it into a
> new folder in the distro and starts a new server from it. The old server
> keeps running until you stop it, which
> [Remove Old Builds](../inspect-stop-clean-up/remove-old-builds.md) does.

### 2. Check the builds

Run [Check the builds](README.md#5-check-the-builds).
