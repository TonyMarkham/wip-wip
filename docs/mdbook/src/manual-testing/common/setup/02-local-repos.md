# 02. Local Repos Setup

> [!PURPOSE]
>
> Makes three repositories under `$env:TEMP\wip-wip-test`: a bare repository, `origin.git`, with one commit on `main`; a clone of it, `clone`, to fetch into; and a second clone, `work`, to make changes in and push from.

### 1. Check nothing from an earlier run is in the way

> [!WHY]
>
> Everything this setup makes goes in `$env:TEMP\wip-wip-test`, and its teardown deletes that folder, so the folder must not exist yet.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
Test-Path "$env:TEMP\wip-wip-test"
```

> [!WARNING]
>
> If it prints `True`, stop here: an earlier test's teardown did not finish.
>
> Run the teardown of the test that made the folder, then start this setup again.

```text expected-result
False
```

### 2. Create the test folder

> [!WHY]
>
> The three repositories go in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Create the bare repository

> [!WHY]
>
> This is the remote the tests fetch from, with `main` as its default branch whatever your `init.defaultBranch` says.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git init --bare --quiet --initial-branch=main "$env:TEMP\wip-wip-test\origin.git"
```

```text expected-result
```

### 4. Clone it as the repository to make changes in

> [!WHY]
>
> Tests push new commits and branches to the bare repository from this clone.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git clone --quiet "$env:TEMP\wip-wip-test\origin.git" "$env:TEMP\wip-wip-test\work"
```

> [!NOTE]
>
> `--quiet` does not hide this warning, and it is expected: the bare repository has no commits yet.

```text expected-result
warning: You appear to have cloned an empty repository.
```

### 5. Put the clone on `main`

> [!WHY]
>
> The empty clone's branch takes its name from your git config, and the first commit must go on `main`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\work" symbolic-ref HEAD refs/heads/main
```

```text expected-result
```

### 6. Make the first commit

> [!WHY]
>
> The bare repository needs one commit on `main` for a clone to fetch.
>
> The fixed name and email keep the commit independent of your git identity.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\work" -c user.name=wip-wip-test -c user.email=wip-wip-test@example.invalid commit --allow-empty --quiet -m "First commit"
```

```text expected-result
```

### 7. Push the commit to the bare repository

> [!WHY]
>
> The bare repository is what the other clone is made from and fetches from.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\work" push --quiet origin main
```

```text expected-result
```

### 8. Clone it as the repository to fetch into

> [!WHY]
>
> The tests run `client fetch` on this clone.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git clone --quiet "$env:TEMP\wip-wip-test\origin.git" "$env:TEMP\wip-wip-test\clone"
```

```text expected-result
```

### 9. Check the clone has the commit

> [!WHY]
>
> This confirms the clone starts in step with the bare repository.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\clone" log --format=%s
```

```text expected-result
First commit
```
