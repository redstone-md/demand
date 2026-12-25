# Voice servers

A TeamSpeak 3 server has a **Voice** tab (`/servers/[id]/voice`, module
`crates/control/server/voice`) instead of Players, Mods and Saves. It shows the
channels with the people in them and manages both. TeamSpeak 6 and Mumble servers
keep the usual tabs: Demand does not speak their admin protocols.

## What the tab does

| Part | Actions | Capability |
|---|---|---|
| Channels and dividers | add, change, reorder, delete, picture, icon | `server.console` |
| People | drag to a channel or "Move to", message, kick, ban | `server.console` |
| Groups of a person | join, leave | `server.settings` |
| Bans | see, lift | `server.console` |
| Server | name, welcome, password, banner, keys that give rights | `server.settings` |

"Ready set" adds channels for talk, music, films and games in the viewer's
language, with pictures and icons, and needs `server.console` and `server.settings`.
It lets everyone open a temporary room, meant for "Your own room"; the right belongs
to the server's default group, so it works in other channels too and stays when that
channel is deleted. Channels whose names exist are skipped, so it is safe to run twice.

The page reads the room every 5 seconds while it is in view. The overview shows the
names of the people too.

Each action is also an [API](../api.md) call and an MCP tool, such as `read_voice`,
`save_voice_channel` or `manage_voice_person`.

## How it reaches TeamSpeak

The control server sends ServerQuery commands to the agent, which runs them inside
one session on the container's own query port. The agent needs `FEATURE_TEAMSPEAK`; an
older one gets a refusal that asks to update it. Demand never publishes the port of a
server that has a `SERVERADMIN_PASSWORD`, whatever the egg is called, so the agent
lifts TeamSpeak's limit of 10 commands in 3 seconds.

The session signs in as `serveradmin` with the `SERVERADMIN_PASSWORD` of the game
settings. A new server gets a random one when the field is empty. A server made
before that needs a password there and a restart.

## Looks

- Pictures are addresses on the panel (`APP_URL`): `/voice/<design>.png`,
  `/voice/<design>-wide.jpg` for dividers, `/art/custom/<id>` for uploads. They do not
  depend on the machine, so they stay when the server moves. People's clients load
  them, so the panel must be reachable for them. TeamSpeak 5 and newer show them in
  the list; TeamSpeak 3 does not. A picture someone set in TeamSpeak itself can be on
  any site, and the tab loads it from there.
- Icons are files in the server's directory,
  `files/virtualserver_<n>/internal/icons/icon_<crc32>`, so they are part of its
  backups. Every version shows them.
- An uploaded picture belongs to `<server>/<channel>` and goes with either of them.

## Bans

Everyone behind Demand's tunnel comes from one address, so a ban by address locks
everyone out. Demand bans the person's identity only, and marks bans by address
made elsewhere.

## Not checked

Moving, messaging, kicking and banning a person has run against tests only, not
against a connected client.
