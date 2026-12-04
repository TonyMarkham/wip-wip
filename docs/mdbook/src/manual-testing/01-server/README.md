# 01. Server

> [!PURPOSE]
>
> These tests check how the client starts and reuses the one server each user has, and how that server behaves when it is killed, its console closes, it runs as administrator, or a client goes away mid-request.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [1. The Client Starts The Server](01-the-client-starts-the-server.md) | With no server running, `client health` starts one and prints its process ID. | All |
| [2. Later Requests Reuse The Server](02-later-requests-reuse-the-server.md) | A second `client health` is answered by the same server. | All |
| [3. A Second Server Stops At Once](03-a-second-server-stops-at-once.md) | A server started by hand while one runs logs that another owns the socket and exits with code 0. | All |
| [4. The Server Outlives Its Console](04-the-server-outlives-its-console.md) | A server a client started keeps running after that client's console window is closed. | All |
| [5. A Killed Server Is Replaced](05-a-killed-server-is-replaced.md) | After the server is killed, the next `client health` starts a new one. | All |
| [6. An Administrator's Server Refuses You](06-an-administrators-server-refuses-you.md) | A server started as administrator refuses an ordinary console's client, which starts no second server. | All |
| [7. A Request Stops When Its Client Goes Away](07-a-request-stops-when-its-client-goes-away.md) | Stopping a `client fetch` with Ctrl+C stops the server's work on it, and the server still answers. | All |

> [!NEXT]
>
> [1. The Client Starts The Server](01-the-client-starts-the-server.md)
