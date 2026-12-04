# 01. Large Repository Setup

> [!PURPOSE]
>
> Makes an empty repository at `$env:TEMP\wip-wip-test\rust` whose `origin` remote is `https://github.com/rust-lang/rust.git`, for a fetch that takes long enough to stop part-way.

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
> The repository goes in it.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
New-Item -ItemType Directory -Path "$env:TEMP\wip-wip-test" | Out-Null
```

```text expected-result
```

### 3. Create an empty repository

> [!WHY]
>
> With no commits, a fetch has to download all of `rust-lang/rust`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git init --quiet "$env:TEMP\wip-wip-test\rust"
```

```text expected-result
```

### 4. Add the large repository as its `origin`

> [!WHY]
>
> `client fetch` fetches `origin` when no remote is named.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\rust" remote add origin https://github.com/rust-lang/rust.git
```

```text expected-result
```

### 5. Check the remote

> [!WHY]
>
> This confirms the repository fetches from `rust-lang/rust`.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
git -C "$env:TEMP\wip-wip-test\rust" remote -v
```

```text expected-result
origin	https://github.com/rust-lang/rust.git (fetch)
origin	https://github.com/rust-lang/rust.git (push)
```
