# Identity and organisations

## Entities

| Entity | What it is |
|---|---|
| `User` | a person who signs in: email and password, or OAuth (Google, Discord, GitHub) |
| `Organisation` | owns servers, libraries, machines, cloud accounts, storage and budgets |
| `Membership` | a user's role in an organisation |
| `ShareLink` | a link that starts one server without an account |

Every user gets a personal organisation. Friends join it by invitation.

## Roles

| Permission | Owner | Admin | Operator | Player |
|---|---|---|---|---|
| Billing, cloud keys, storage, delete organisation | yes | no | no | no |
| Create and delete servers, change eggs and variables | yes | yes | no | no |
| Console, files, stop a server with players | yes | yes | yes | no |
| Start a server, swap an idle one | yes | yes | yes | yes |
| See status and player count | yes | yes | yes | yes |

## Share links and the Discord bot

A share link or a Discord command can start a server on behalf of the owner.
Both carry the owner's limits: the budget, `max_session` and the schedule. A
link can be revoked and can expire.

## Secrets

Cloud keys, storage tokens and restic passwords are encrypted with the
organisation's data key; see [compute.md](compute.md#credentials).
