# Run The Client

> [!PURPOSE]
>
> Run the client, and check that the server in the distro is healthy.

> [!SETUP]
>
> [Start The Distro](start-the-distro.md)

Every command on this page runs in PowerShell, at the repo root.

### 1. Run the client

> [!WHY]
>
> `cargo run` builds the client if it changed, then runs it.

> [!IMPORTANT]
>
> After any commit, checkout or pull, build the server again first, as in
> [Build the server](../build.md#2-build-the-server), even if only the client
> changed. The commit changes the client's version, so the client replaces
> the server, and a server built from the old commit fails its version check.

> [!NOTE]
>
> Run it in the PowerShell window where [Start The Distro](start-the-distro.md)
> set `$Distro`. The name after `wsl` only labels the line the client prints:
> the port in `wip-wip.toml` decides which distro it reaches. The first run
> copies the server in and starts it; later runs find it running and leave it
> alone.

```powershell shell-windows
cargo run -p wip-wip -- wsl $Distro
```

> [!WARNING]
>
> If it fails, the client's error line names what went wrong: look it up in
> [When A Run Fails](when-a-run-fails.md).

> [!NOTE]
>
> cargo prints its own build lines first. The commit hash after `0.1.0+` and
> the pid vary.

```text expected-result
Ubuntu-26.04: wip-wip-server ok, version 0.1.0+534b041, pid 2157
```

> [!NEXT]
>
> [Run A Changed Server](run-a-changed-server.md)
