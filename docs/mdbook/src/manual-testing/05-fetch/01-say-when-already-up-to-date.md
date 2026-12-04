# 1. Say When Already Up To Date

> [!PURPOSE]
>
> A fetch that brings nothing new prints `already up to date`.

> [!SETUP]
>
> [02. Local Repos](../common/setup/02-local-repos.md)

### 1. Fetch into the clone

> [!WHY]
>
> The clone was made from the bare repository and nothing has been pushed since, so nothing changes.

> [!IMPORTANT]
>
> Run in: your own console.

```powershell shell-windows
.\target\debug\client.exe fetch "$env:TEMP\wip-wip-test\clone"
```

```text expected-result
already up to date
```

> [!TEARDOWN]
>
> [04. Local Repos](../common/teardown/04-local-repos.md)

> [!NEXT]
>
> [2. Report A Moved Branch](02-report-a-moved-branch.md)
