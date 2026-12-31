# Identity and team access

Code: `crates/control/server/auth` (accounts, sessions, OAuth, instance
settings) and `crates/control/server/access` (grants, invites, the access
check).

## Accounts

| Entity | What it is |
|---|---|
| `User` | a person who signs in with email and password, or with Google, Discord or GitHub |
| `Grant` | access one account gives another to its resources: a preset or permissions, and a server scope |
| `Invite` | a single-use link that creates an account, or adds a grant to an existing one |

Every account owns its own servers, machines, cloud keys and storage. Team
access never moves ownership: it lets another account act on the owner's
resources.

The first account of an instance becomes its admin and can never be removed or
demoted by anyone, including other admins. It is made in the setup wizard with
the instance's one-time code ([setup.md](setup.md#the-code)), by password or
OAuth; until then every other way to register is refused.

## Registration

The admin page sets who can create an account:

| Mode | Who can sign up |
|---|---|
| Invite only (default) | people with a valid invite link |
| Open | anyone, with email and password or OAuth |

In invite-only mode the sign-up page shows a notice instead of the form, and an
OAuth sign-in from an address without an account is refused unless it started
from an invite link (`/auth/<provider>?invite=<token>`).

## Invites

An owner, or a member with `members.manage`, invites an email address on the
Team page with a preset or custom permissions and a server scope.

- The link is `$APP_URL/invite?token=…`. With `SMTP_URL` set it is emailed; it
  is always shown once to copy, so it can be sent by other means.
- Only the SHA-256 of the token is stored. "New link" on a pending invite
  replaces the token and shows the new link; the old one stops working.
- A link works once and for 7 days, and can be revoked.
- Opening it without an account shows a sign-up form with the address filled
  in and locked: name and password, or OAuth. The account is created with its
  email already verified, and the grant is attached.
- If the address already has an account, the page asks to sign in and returns
  to the invite to accept it.
- An invite is bound to its address, and the account's email must be
  verified. A visitor signed in with another account sees the address masked
  (`f…@example.com`) and is offered to sign out and continue; accepting is
  refused. OAuth through an invite link creates an
  account only when the provider's verified email is the invited one.

An account holds at most one grant from an owner: accepting a second invite
from the same owner is refused, so a link cannot raise or lower existing access.

## Permissions

| Permission | Allows |
|---|---|
| `server.view` | see a server, its status, players and address |
| `server.power` | start and stop |
| `server.console` | read the console and send commands; kick, ban, op and whitelist players on a running server |
| `server.files` | files, plugins and mods |
| `server.settings` | settings, game variables, `server.properties`, the player lists of a stopped server, bridge, the server's domain |
| `server.backups` | back up and restore |
| `server.create_delete` | create servers in the owner's account and delete them |
| `machines.manage` | add, remove and see the owner's machines |
| `clouds.manage` | cloud keys, budgets and cloud machines |
| `storage.manage` | storage targets and drives |
| `domains.manage` | the owner's DNS zones: connect, replace the token, remove |
| `members.manage` | invite, edit and remove the owner's members |

Any server permission includes `server.view`. A grant's scope is all servers,
including future ones, or a list of servers; the scope applies to the
`server.*` permissions.

## Presets

| Preset | Permissions |
|---|---|
| Player | view, power |
| Operator | view, power, console, files, backups |
| Admin | every `server.*` permission, including create and delete |
| Co-owner | every permission; cannot hand out Owner, Co-owner or `members.manage` |
| Owner | every permission, the same as the account's owner |
| Custom | the permissions and servers picked |

Co-owner and Owner always cover all servers. Only the owner, or an Owner
member, can grant Owner, Co-owner or `members.manage`. Anyone else with
`members.manage` hands out only permissions they hold, on servers they reach,
and cannot change their own access. An address that already has access to the
team, or the inviter's own, cannot be invited again: its access changes
through editing the member, and a second invite link for it is refused.

An Owner grant from an instance admin also makes the member an instance admin
while the grant exists. This is how two people run one instance. It does not
pass further: an Owner invited by that member gets the member's resources, not
instance admin rights, unless the grantor is an admin in their own right.
Admins by grant use the admin pages but cannot change stored roles or delete
accounts; otherwise they could make a lasting admin that removing their grant
would not take back.

## Inviter protection

Every grant records who invited the member (`invited_by`). Nobody can remove,
demote or edit the grant of the account that invited them, or of any account
above it in that chain, whatever their preset. An owner can still remove the
accounts they invited and the accounts below them. The application layer
enforces this; the Team page shows the reason in place of the edit and remove
buttons.

## Enforcement

`signed_in` builds an `Actor` for every request: the user and all grants they
hold. `Actor::can(owner, permission, server)` answers every access question,
so a removed or changed grant applies on the next request.

- An owner and an instance admin may do anything on the owner's resources.
- A resource the actor cannot see answers 404; a visible one without the
  permission answers 403.
- Lists show the viewer's own resources and those shared with them, marked
  "Shared by <owner>".
- Create forms show an Account select when the viewer may create in someone
  else's account.
- Start on someone else's automatic server without a machine creates one in
  the owner's clouds only when the member also has `clouds.manage` there; the
  same goes for keeping a server [only in the cloud](servers.md#automatic-placement), which then lets everyone who
  may start it create its machine, and for turning on a bridge's **Create a machine when a player
  connects**. Offering a machine to automatic placement needs
  `machines.manage`; the idle policy and EULA consent are settings.
- Bridge wake, the agent gateway and background tasks run as the system and do
  not use grants.

Actions on someone else's server (power, settings, domain, files, backups, restores)
are written to the server's console log with the member's name.

## API tokens

A personal API token lets a script or an AI agent act as its owner. Settings →
**Apps and tokens** creates one with a name and shows the secret once:
`dmd_pat_` followed by 64 hex characters. The database keeps only its SHA-256,
the last four characters (to tell tokens apart), the name, the creation time
and the last use, which is written at most once a minute. An account holds up
to 50 tokens. Revoking a token deletes it; deleting the account deletes its
tokens.

Send the token as `Authorization: Bearer dmd_pat_...`. The `signed_in` guard
reads it only when the request has no session cookie, and then runs with the
owner's grants, like a browser session would. The middleware that sends
signed-out visitors from `/dashboard`, `/settings` and `/admin` to the login
page lets such requests through.

A token cannot manage tokens, change the password, unlink sign-in providers,
revoke devices, sign out or delete the account: those actions and the settings
page use the `browser_session` guard, which needs a session cookie and answers
403 otherwise.

## Connected apps

An AI app that speaks OAuth, such as ChatGPT, gets its own access instead of a token somebody copies
([api.md](../api.md#connected-apps)). The person approves it in a browser session and chooses View only or Full
control; the choice is kept with the connection and checked for every tool of the MCP endpoint. The app's tokens
work there alone, and no more than a personal token can they manage tokens, the password, devices or the account.
Disconnecting an app or deleting the account ends its access at once. The database keeps only hashes of codes and
tokens.

## Limits

- Spending on the Clouds page is the viewer's own.
- The admin's server list shows their own and shared servers; other servers
  open by URL.
- Plugin installs are not written to the console log.

## Secrets

Cloud keys, storage tokens, [notification](notifications.md) channels and restic
passwords are encrypted with the
instance's data key; see [compute.md](compute.md#credentials).
