# 6. Run A Book Test In A Container

> [!PURPOSE]
>
> Runs one of the book's tests, [Manual Testing 03.1, Name A Stopped Agent](../../manual-testing/03-ssh-agent/01-name-a-stopped-agent.md), inside a throwaway container, then removes the container.
>
> The test stops the SSH agent. Inside the container it stops the container's agent, and your PC's agent keeps running.

> [!NOTE]
>
> Run every step in your own console from the repository root, except steps 5 to 10, which run in the container's console, the window step 4 opens.

### 1. Build the client and server

> [!WHY]
>
> The container runs the client and server built on your PC, through the shared repository folder.
>
> Building every time makes sure the container runs your current code. When nothing has changed, it finishes in a few seconds.

> [!WARNING]
>
> The first build takes several minutes and prints nothing while it runs.
>
> If it fails because it cannot replace `target\debug\wip-wip-server.exe`, a server is still running:
>
> - on your PC: stop it as [00. Before You Start](../../manual-testing/00-before-you-start/00-before-you-start.md) step 1 says, then run this step again;
> - in a container from an earlier run: remove it with step 11, then run this step again.

```powershell shell-windows
cargo build --workspace --quiet
```

```text expected-result
```

### 2. Check the client and server are built

> [!WHY]
>
> This confirms the build made both programs the container needs.

```powershell shell-windows
Test-Path target\debug\client.exe, target\debug\wip-wip-server.exe
```

> [!WARNING]
>
> If either line says `False`, go back to step 1.

```text expected-result
True
True
```

### 3. Check no container is left from an earlier run

> [!WHY]
>
> The container is called `wip-wip-test`, and Docker allows only one container with a name.

```powershell shell-windows
docker container ls --all --filter 'name=^wip-wip-test$' --format '{{.Names}}'
```

> [!WARNING]
>
> If it prints `wip-wip-test`, an earlier run did not finish: remove that container with step 11, then run this step again.

```text expected-result
```

### 4. Start the container

> [!WHY]
>
> This starts a container from the test image, in its own small virtual machine, and opens a new window with a PowerShell console inside the container: the container's console.
>
> Your own console stays as it is, for steps 11 and 12.
>
> The container has no copy of the repository and builds nothing. The `--mount` part of the command shares your repository folder on your PC with the container, where it appears as `C:\wip-wip`. That is how the client and server you built in step 1 get into the container: it runs them straight from your `target\debug` folder.
>
> The container sees your folder as it is right now, not a snapshot, so a later build on your PC shows up in the container at once.
>
> The folder is shared read-only, so nothing in the container can change it.

> [!WARNING]
>
> The new window can take up to a minute to show a prompt, with nothing in it while the container starts.
>
> If the new window closes by itself, Docker could not start the container, such as when a container named `wip-wip-test` already exists: go back to step 3.

```powershell shell-windows
Start-Process docker -ArgumentList 'run', '--name', 'wip-wip-test', '--isolation=hyperv', '--interactive', '--tty', '--mount', ('"type=bind,source={0},target=C:\wip-wip,readonly"' -f $PWD.ProviderPath), '--workdir', 'C:\wip-wip', 'wip-wip-test:ltsc2025'
```

```text expected-result
```

> [!NOTE]
>
> The new window shows:

```text expected-result
PowerShell 7.7.0
PS C:\wip-wip>
```

### 5. Check you are in the container

> [!WHY]
>
> Steps 6 to 9 must run inside the container, never on your PC.
>
> Inside the container you are `ContainerAdministrator`, an administrator of the container only.

> [!IMPORTANT]
>
> Run in: the container's console, the window step 4 opened.

```powershell shell-windows
$env:USERNAME
```

> [!WARNING]
>
> If it prints your own user name, you typed it in your own console: switch to the window step 4 opened and run this step again.

```text expected-result
ContainerAdministrator
```

### 6. Fetch GitHub's key

> [!WHY]
>
> Before the client talks to GitHub over SSH, it checks the server really is GitHub, against a list of servers you trust. A new container's list is empty, so without GitHub on it the test fails for the wrong reason.
>
> The key goes in a file of its own first, so you can check it before trusting it.

> [!IMPORTANT]
>
> Run in: the container's console.

```powershell shell-windows
ssh-keyscan -t ed25519 github.com 2>$null | Set-Content "$env:TEMP\github-host-key"
```

```text expected-result
```

### 7. Check the key is GitHub's

> [!WHY]
>
> GitHub publishes its key's fingerprint, so you can check the key came from GitHub and not from someone in between.

> [!IMPORTANT]
>
> Run in: the container's console.

```powershell shell-windows
ssh-keygen -lf "$env:TEMP\github-host-key"
```

> [!WARNING]
>
> Compare the part starting `SHA256:` with the ED25519 fingerprint on GitHub's "GitHub's SSH key fingerprints" page.
>
> If it differs, or it prints an error, stop here: leave the container with step 10, then remove it with step 11.

```text expected-result
256 SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU github.com (ED25519)
```

### 8. Trust GitHub's key

> [!WHY]
>
> This puts GitHub on the container's list of trusted servers.

> [!IMPORTANT]
>
> Run in: the container's console.

```powershell shell-windows
New-Item -ItemType Directory -Force "$HOME\.ssh" | Out-Null; Move-Item "$env:TEMP\github-host-key" "$HOME\.ssh\known_hosts"
```

```text expected-result
```

### 9. Run the test

> [!WHY]
>
> This is the book's test, run exactly as written, but inside the container.

> [!IMPORTANT]
>
> Run the Setup, every step and the Teardown of [1. Name A Stopped Agent](../../manual-testing/03-ssh-agent/01-name-a-stopped-agent.md) in the container's console.
>
> Where a step says to open a console with **Run as administrator**, use the container's console: inside the container you are already an administrator.
>
> Do not run [00. Before You Start](../../manual-testing/00-before-you-start/00-before-you-start.md) in the container. The parts of it this test needs are already done:
>
> - steps 1 and 2 of this page built the client and server on your PC;
> - steps 6 to 8 of this page made the container trust GitHub's key.
>
> The rest of it checks your SSH key and GitHub login, which this test does not use: its Setup stops the SSH agent.

> [!WARNING]
>
> If a step prints something other than its expected result, still run the Teardown, then report what the step printed.

### 10. Leave the container

> [!WHY]
>
> Leaving the container's console stops the container and closes its window. Steps 11 and 12 run in your own console.

> [!IMPORTANT]
>
> Run in: the container's console.

```powershell shell-windows
exit
```

```text expected-result __unverified__
```

### 11. Remove the container

> [!WHY]
>
> The container is thrown away after each run, so the next run starts fresh from the test image.

> [!WARNING]
>
> This deletes the `wip-wip-test` container and everything the test changed inside it, stopping it first if it is still running. The test image and your repository are not touched.

```powershell shell-windows
docker container rm --force wip-wip-test
```

```text expected-result __unverified__
wip-wip-test
```

### 12. Check the container is gone

> [!WHY]
>
> This confirms the next run can start a container named `wip-wip-test`.

```powershell shell-windows
docker container ls --all --filter 'name=^wip-wip-test$' --format '{{.Names}}'
```

> [!WARNING]
>
> If it prints `wip-wip-test`, go back to step 11.

```text expected-result __unverified__
```
