# Players' launcher

Demand is a host for [Relic](https://github.com/redstone-md/relic), a Minecraft
launcher. A player enters the panel's address in it once, signs in, presses Play
and is on the server: the launcher installs the game, the loader, Java and the
server's mods. The **Launcher** tab of a Minecraft Java server
(`/servers/[id]/launcher`, module `crates/control/server/launcher`) turns this on.
It is off by default and set per server.

Relic is a separate program. Demand speaks version 1 of its protocol and needs no
change in it.

## What turning it on changes

| From the next start | Why |
|---|---|
| `online-mode=true`, `enforce-secure-profile=false` in `server.properties` | the server checks who joins; launcher players have no chat keys from Mojang |
| the start gets [authlib-injector](https://github.com/yushijinhun/authlib-injector) as a Java agent | the check asks this panel, not Mojang |

So only players with a launcher account can join, and nobody joins under another
player's name. A player's id is the one a server without Mojang's check gives the
name (`OfflinePlayer:<name>`, MD5). On a server that ran with `online-mode=false`
players therefore keep their inventories. On one that checked Mojang accounts they
become new players; the tab says so before it asks.

Turning it off takes the server out of the launcher at once. The next start goes
without the agent and with the `online-mode` the server had before.

The agent of the machine loads the jar itself, checks its SHA-512 and mounts it
read-only, so nothing is added to the server's files. It needs an agent as new as
the panel; with an older one the start is refused with a message.

## Accounts

A player has a name and a password, no email and no access to the panel. One
account works on all servers in the launcher.

- An account needs an invite code. A code for one name works once and keeps that
  name free for it. A code for any name works 1 to 100 times. Codes end after 1 to
  365 days.
- Names are compared without regard to capitals, but kept as the owner or the player
  wrote them, since the id depends on them.
- A name comes with its things and rights on the servers. Invite people who have
  already played, operators above all, by name.
- "New password" gives a code that sets one, for a day. Blocking ends the player's
  sessions; it does not remove them from a running game.
- Deleting an account frees the name.

Players and invites need the `members.manage` capability, the rest of the tab
`server.settings`. The launcher at one address lists the servers of the account
that set the panel up, not those of other accounts on the instance.

## Skins and capes

Players choose a skin in the launcher. The owner gives capes, and can change a skin
too, under "Skin and cape" in a player's menu. A skin is a PNG of 64 by 64 or 64 by 32
pixels, a cape of 64 by 32 or 22 by 17. Files are drawn anew before they are stored, so
nothing but pixels reaches the games. Heads in the panel come from the same skin.

A player who chose no skin wears the one of the Minecraft account with the same name,
and Steve's when there is no such account or it has no skin. The panel gets both from
Mojang with the lookups of [player heads](servers.md#players) and serves them itself;
a skin changed at Mojang arrives within a day. With `PLAYER_HEADS=off`, or while Mojang
cannot be reached and nothing is kept, the game picks one of its own skins.

Games show only textures signed by their login server. Demand signs with an RSA key of
its own, made at the first use and kept in the settings, sealed with the master key.
With another master key players join without skins, and the panel's log says so, until
the old one is put back.

## Look and news

`/servers/launcher` ("Look and news" on the tab) holds what all servers in the launcher
share: its title, logo, wallpaper and colours, up to 8 links, 30 posts, players and
invites. It needs `members.manage`. Posts are Markdown and can have a picture each.

Players choose one of four looks in the launcher: Panorama, Shelf, Island and Library.
The preview shows all of them.

Each server shows its banner from the panel: an uploaded picture, a design or the
pack's own. On the server's Launcher tab the owner can choose a landscape instead:
`mine`, `deep`, `forest`, `desert` or `snow`. They come with Relic, each with a floating
island for the Island look. A server with neither gets a landscape that stays the same.

The wallpaper stands behind the sign-in and behind the page of servers without a banner;
their cards keep the landscape.

Pictures are PNG, JPEG or WebP: a logo up to 1 MB, the others up to 4 MB. They are kept
with the [servers' own art](servers.md) and are open to anyone, as the launcher shows
them before signing in.

## Invite link

An invite is one link, `/play/<code>`: the launcher's download, the address and the
code, in the order they are needed. It offers Relic's installer for the visitor's system
(Windows, macOS, Linux packages or a command for other systems). The page is open to anyone who has the code and
names the servers; with a wrong or used up code it says nothing about the instance.

## Files for players

| The server runs | The list comes from |
|---|---|
| a pack installed by Demand, from a site or your own file | the pack itself, with the mods only players need. See [modpacks.md](modpacks.md) |
| a pack from the FTB installer (`.manifest.json`) | FTB's API |
| anything else | the loader and version found on the server |

The server's own `mods/` folder is then laid over it: mods the owner added go to the
players, other versions replace the pack's, switched off ones are left out. Mods that
run only on a server stay there.

The launcher checks every file by SHA-256. Modrinth and CurseForge do not publish it,
so Demand reads such a file once and remembers the digest. A large CurseForge pack
takes some minutes the first time. The list is kept, so players can prepare the game
while the machine is off.

Players load from Modrinth, CurseForge or FTB directly; the panel answers with a
redirect. It serves only the files no site has: a pack's configuration and mods the
owner uploaded. They lie in `LAUNCHER_DIR`. Mods whose authors allow downloads only
from CurseForge itself are listed on the tab. Uploading the same file to the server's
mods fills the gap.

Files with the same contents stand far apart in the list. Relic loads them in order, some at
once, and stops when two equal ones overlap.

Demand looks for changes every two minutes and after a failure again in 15 minutes.
"Gather again" does it now.

## What players choose

"Optional mods" on the tab lists every mod players get. A mod made optional is off in Relic
until the player switches it on; one that the pack leaves to the player starts out optional.
Mods whose authors say on Modrinth that both sides need them cannot be optional. Of mods
Modrinth does not know nobody can tell, so the list says to check them.

- Names, descriptions, icons and dependencies come from Modrinth. Icons are redrawn as PNG
  and served by the panel. Where a mod needs another one
  that is optional here too, Relic switches that on with it. Dependencies its author calls
  optional are left out.
- A choice belongs to the mod's Modrinth project, or to its file name without versions, and
  so outlives updates. While Modrinth does not answer, players still get the files; what is
  known about new mods follows once it does.
- "Players may add their own" allows mods, resource packs and shaders one by one. Where it is
  off, Relic removes what the server did not send before the game starts. By default resource
  packs and shaders are allowed, mods are not.

Changes reach open launchers with the next look at the server; nothing is gathered again.

## Play

1. The launcher asks for the list, loads what changed and signs in to the game.
2. With "Play starts the server" on, that sign-in starts a sleeping server, by the
   same rules as the Start button. No cloud machine is created for it.
3. The game joins by itself when the server runs, starts right now, or sleeps behind a
   bridge that wakes it. In the last case the player waits in the
   [limbo](bridges.md#limbo), also through a restart.

After a crash players have to join again: the connection is encrypted, so the bridge
cannot move them.

## Addresses

The launcher takes plain HTTP only inside a home network, and `APP_URL` must be
reachable for the players and from the game's container. The tab names the problem
when it is `localhost` or public without HTTPS.

Before a player signs in, the launcher gets the names and pictures of the listed
servers, not their addresses.

| Path | For |
|---|---|
| `/api/v1/…` | the launcher: accounts, servers, files |
| `/play/<code>` | invited players |
| `/api/yggdrasil/textures/<sha256>` | games: skins and capes |
| `/api/yggdrasil/…` | games and servers: who joins. Mojang's interface in the form authlib-injector defines |

Sign-in and registration are limited per address and per name.

## Tables

| Table | Holds |
|---|---|
| `launcher_players` | names, ids, Argon2 hashes of passwords, hashes of reset codes |
| `launcher_invites` | open codes, readable so the owner can send them again |
| `launcher_tokens` | hashes of the tokens of launchers (180 days) and games (7 days) |
| `launcher_servers` | per server: on or off, description, landscape, choices, the `online-mode` to put back |
| `launcher_mods` | mods the owner made optional, or not |
| `launcher_digests` | SHA-256 of files by the digest their publisher gives |
| `launcher_textures` | skins and capes |

The look, the posts and the sealed signing key are in the instance's settings.
