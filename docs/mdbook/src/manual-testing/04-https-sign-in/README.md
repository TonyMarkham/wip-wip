# 04. HTTPS Sign-In

> [!PURPOSE]
>
> These tests check how the client signs in to the private repository `https://github.com/TonyMarkham/Forksmith.git`: with Git Credential Manager's saved login, and by asking you when none is saved.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [1. Use The Saved Login](01-use-the-saved-login.md) | With a saved login, `client git` lists the branches without asking for anything. | All |
| [2. Ask For A Login When None Is Saved](02-ask-for-a-login-when-none-is-saved.md) | With no saved login, the client asks for a user name and a token, and the token is not shown. | All |
| [3. Ask Again After A Refused Login](03-ask-again-after-a-refused-login.md) | After a wrong token, the client says the login was refused and asks again. | All |
| [4. Give Up After Three Refused Logins](04-give-up-after-three-refused-logins.md) | After three wrong tokens, the client stops asking. | All |
| [5. Refuse To Ask Without A Terminal](05-refuse-to-ask-without-a-terminal.md) | With standard input piped, the client asks nothing and says why. | All |
| [6. Fetch Asks For A Login Too](06-fetch-asks-for-a-login-too.md) | `client fetch` asks for a login the same way `client git` does. | All |

> [!NEXT]
>
> [1. Use The Saved Login](01-use-the-saved-login.md)
