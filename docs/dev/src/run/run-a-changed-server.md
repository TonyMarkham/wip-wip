# Run A Changed Server

> [!PURPOSE]
>
> Get a changed server into the distro and run it.

> [!SETUP]
>
> [Start The Distro](start-the-distro.md)

The client replaces the server only when the server's version differs from
its own, and the version changes only with the commit. So after you change the
server, a plain run can leave the old one running.

Windows blocks run in PowerShell, at the repo root. Linux blocks run in the
distro's window from [Start The Distro](start-the-distro.md).

### 1. Rebuild the server

```powershell shell-windows
cargo build --release --target x86_64-unknown-linux-musl -p wip-wip-server
```

> [!NOTE]
>
> cargo first prints a `Compiling` line for each crate it rebuilds.

> [!EXPECTED]
>
> cargo ends with a ``Finished `release` profile`` line.

### 2. Stop the old server, if the change isn't committed

> [!WHY]
>
> A committed change already has a new version, so the client replaces the old
> server itself: skip to step 3. An uncommitted one has the same version, so
> stop the old server, and the next run copies in the new one.

> [!WARNING]
>
> If it says `server.pid` doesn't exist, no server is running, and the next
> run starts the new one anyway: go on to step 3.

```bash shell-linux
kill "$(cat ~/.local/share/wip-wip/server.pid)"
```

```text expected-result __unverified__
```

### 3. Run the client

```powershell shell-windows
cargo run -p wip-wip -- wsl $Distro
```

> [!WARNING]
>
> If it fails, look up the client's error line in
> [When A Run Fails](when-a-run-fails.md).

> [!EXPECTED]
>
> The same health line as in [Run The Client](run-the-client.md), with a new
> pid.

> [!NEXT]
>
> [When A Run Fails](when-a-run-fails.md)
