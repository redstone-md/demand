# Games

Demand uses Pterodactyl and Pelican eggs as its native game format. Any egg
imports without changes. Demand adds what eggs lack for on-demand hosting in
a separate overlay file.

## Sources

| Repository | Licence | Eggs (2026-12-17) |
|---|---|---|
| [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft) | MIT | 91 JSON, 13 YAML |
| [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd) | MIT | 222 JSON, 29 YAML |
| [pelican-eggs/voice](https://github.com/pelican-eggs/voice) | MIT | TeamSpeak 3, TeamSpeak 6, Mumble, Gryt |
| other `pelican-eggs/*` category repositories | MIT | imported the same way |
| [pterodactyl/yolks](https://github.com/pterodactyl/yolks), `pelican-eggs/yolks` | MIT | runtime images the eggs reference |

`pelican-eggs/eggs` is read-only since May 2024; its eggs moved to the
category repositories. Demand keeps the MIT notices of everything it bundles.

## Formats

| `meta.version` | Format |
|---|---|
| `PTDL_v1` | Pterodactyl JSON of old panels: images are a plain list |
| `PTDL_v2` | Pterodactyl JSON, most eggs today |
| `PLCN_v1`, `PLCN_v2`, `PLCN_v3` | Pelican YAML or JSON |

The `demand-eggs` crate (`crates/eggs`) parses each format, JSON or YAML, into
one `Egg` model; the control plane and the agent both use it. Eggs update from
their `meta.update_url`.

Field types drift between formats and exporters, and the parser accepts each
variant seen in the egg repositories:

| Field | Variants |
|---|---|
| `config.files`, `config.startup` | JSON text (`PTDL_v2`, `PLCN_v1`, `PLCN_v2`, `PLCN_v3` JSON), map (`PLCN_v3` YAML) |
| `startup` / `startup_commands` | one string before `PLCN_v3`, named map in `PLCN_v3` (the first is the default) |
| `docker_images` | label-to-image map, plain list, `null` |
| `variables[].rules` | `required\|max:20` text, list, empty map |
| `variables[].default_value` | string, number, boolean |
| `tags`, `features`, `file_denylist` | list, empty map, empty string, `null` |
| `config.startup.done` | string or list; any entry marks the server online |
| `config.stop` | console command, or `^C`, `^SIGINT`, `^SIGTERM`, `^SIGABRT`; other signals mean SIGKILL, as in Wings |

`cargo test -p demand-eggs -- --ignored` with `DEMAND_EGG_CORPUS` pointing at
clones of the `pelican-eggs/*` repositories parses every egg in them; on
2026-12-17 all 638 parse.

## Catalogue

The console's **Games** page (`/games`, module `crates/control/server/games`)
lists the games, 60 a page, searchable by the name of a game, an egg or its
author. Every signed-in user sees it; only admins import and remove eggs.

### Games with several server programs

An egg is a server program, not a game: Paper, Forge and Velocity are all
Minecraft. The library shows such a game once, and its page (`/games/in/[game]`)
lists the programs by what they add: nothing, plugins, mods, a ready modpack, or something special
such as Bedrock and proxies. A new server asks for the program right after the
game (`/servers/new/in/[game]`).

Eggs have no field for this, so `server/games/domain/family.rs` reads the game and
the program from the egg's name. Minecraft, Terraria, Valheim, V Rising, Stationeers,
Space Engineers and Assetto Corsa are such families; an imported egg joins its family by itself, and an egg nobody knows stays a game of
its own. A server shows both, as in "Minecraft · Paper". Egg ids and existing
servers do not change.

### Import

| Import | Rules |
|---|---|
| URL | HTTPS only, at most 3 redirects, 15 s, 1 MiB. A `github.com/.../blob/...` link is fetched from `raw.githubusercontent.com`. |
| File | JSON or YAML upload, at most 1 MiB. |

The egg is parsed with `demand-eggs` before it is stored, so a broken file is
refused with the parser's message. Eggs are keyed by their UUID (or the
derived one, see [Overlay](#overlay)): importing the same egg again replaces
it, which is how an admin updates one. The table `eggs` keeps the original
file next to the summary the page shows, so servers are created from the
exact text that was imported.

Each egg has a page (`/games/[id]`) with its variables, start command, runtime
images and a shortcut to a new server from it. Hidden variables and their
defaults show only to admins.

### Built-in eggs

Demand ships 267 eggs in `crates/control/eggs/`: 41 for Minecraft (servers,
loaders, modpacks, proxies), 222 for other games and 4 voice servers. Most began as
eggs of `pterodactyl/panel`, `pterodactyl/game-eggs` and `pelican-eggs/*`, the others are Demand's own; `eggs/NOTICE.md` has each
file's source commit and the MIT notice, `eggs/CHANGES.md` what Demand changed in it and why. They are compiled
into the binary and upserted on every start, so an update arrives with a Demand release.

A release can add a variable to a built-in egg. A server made before that has no value for it and starts with the
variable's default in the start command and the installer, but not in its environment or config files, where its
owner may have set the same by hand. Start commands of built-in eggs therefore test a variable (`[ -z "$PVP" ] ||`)
before they write it to a file. Saving the server's **Game** tab stores a value for every variable, and from then on config files follow them.

| Origin | Set by | Edit | Remove |
|---|---|---|---|
| `builtin` | start-up seed | no | no |
| `imported` | URL or file import | yes | yes |
| `copy` | **Duplicate** on an egg's page | yes | yes |

An egg joins the catalogue when its runtime and installer images exist and its
download sources answer. Eggs that fail this are left out and can still be imported, Portal Knights, Waterfall, Nukkit, Bannerlord, Assetto Corsa Competizione and Chivalry among them. Of the 80 games
added in December 2026, 71 were installed and started through Demand; ICARUS, Craftopia, SCUM, Renown, Zombie Panic!
Source, Codename CURE, Day of Infamy, Military Conflict: Vietnam and Tower Unite were not, being too large for the test
machine. Of the older ones about a third were started again after their settings changed; some need a paid account.
Of the eleven that came after 0.1.0, seven were installed and started; Hytale, Canvas, LeviLamina and SCP:SL EXILED
were not run yet. SteamCMD can fail on a fresh machine and still report success, so the installers try three times and check the
game's manifest; an install that fails shows the installer's log.

An admin changes a built-in egg by duplicating it: the copy gets a new UUID,
the name `<name> (copy)` and no `meta.update_url`, so imports and updates of
the original never overwrite it. `/games/[id]/edit` edits the copy's source
(JSON or YAML) in place; the egg's UUID stays pinned to the stored one. An
import or seed never replaces an egg of another origin with the same UUID.

### ARM machines

Games with a Java image run on ARM machines as they are; Hytale has an image of its own and is not placed there yet.
Other games come as x86 programs, which an ARM machine runs only through
the emulator box64. An egg says that its game works that way by offering an image tagged `box64` beside its usual one:

```json
"docker_images": { "Debian": "ghcr.io/pelican-eggs/yolks:debian", "ARM": "ghcr.io/pterodactyl/yolks:box64" },
"startup": "$(command -v box64) ./bedrock_server"
```

Nobody chooses that image: a server takes it when it starts on an ARM machine (`Egg::arm_image`). The files are the
same x86 ones on both kinds, so a server moves between them like any other, and `$(command -v box64)` is empty where
no emulator is needed. Minecraft Bedrock, Factorio, TeamSpeak 3 and TeamSpeak 6 have it. An imported egg with only a
`box64` image runs on ARM machines alone.

### What the settings mean

An egg names its variables for an admin, in English, and checks them as text. `eggs/settings/<file>.yaml` explains
each built-in egg to a player (`server/games/domain/guide.rs`):

```yaml
about: { en: What the game is, ru: Что это за игра }
memory: 4096          # MiB a new server for a few friends starts with
port: 28015           # the game's usual port; left out where it is 25565 or not known
settings:             # in the order the form shows them
  - env: DIFFICULTY
    group: rules      # main, access, world, rules, network, updates or advanced
    label: { en: Difficulty, ru: Сложность }
    hint: { en: Changes the damage of monsters., ru: Меняет урон чудовищ. }
    options:
      - { value: "0", label: { en: Peaceful, ru: Мирная } }
```

| Key | Effect |
|---|---|
| `options` | names for the values of an `in:` rule; without that rule, suggestions beside free text |
| `on`, `off` | the two values of a switch, where the rules do not tell |
| `min`, `max` | bounds of a number, where the rules have none |
| `long`, `secret` | several lines; a value hidden until asked for |
| `generate` | a new server gets a random value, for administrator passwords; the egg's default is empty |

`common.yaml` explains what many games share; a game's own file wins. The control follows from the egg's rules:
`boolean` and `in:0,1` are a switch, another `in:` a select, a number with near bounds a slider, and a name with
`PASS` or `TOKEN` a hidden text. An imported egg has no guide, so its fields keep the egg's words, with the same
controls. A switch sends the spelling the egg's default has (`1` or `true`).

A new server asks for the first four groups, at most 12 settings, and always for those it cannot start without; the
rest keep their defaults. The Game tab of a server has every group. A test fails when a built-in
setting lacks a language, a value lacks a name or a default breaks its own rules.

## Artwork

The `art` module (`crates/control/server/art`) gives every egg and server an
`art` field (`ArtView`): addresses of a banner, a cover and an icon, or the id
of a design the UI draws. A server's own choice wins over its egg's, and that
over the game's artwork from Steam.

### From Steam

`crates/control/eggs/art.json` lists the known games: the Steam app id of the
game (not of its dedicated server), the names its eggs go by and its files on
Steam's CDN. An egg is matched by name; a name in the table that starts with
`=` has to match whole, since "Rust" is also a language. `"rename": true` shows the game's title in place of an egg name such
as "nmrih". Minecraft, Mumble,
TeamSpeak and unknown eggs have no artwork, and the UI draws theirs.

`GET /art/steam/<app>/<banner|cover|icon>` answers only for apps in the table,
so it cannot be pointed at another address. The first request fetches the file
(15 s, 4 MB, no redirects, checked by its first bytes) into `ART_CACHE_DIR`;
later ones read it from there, also without internet access. When Steam cannot
be reached the answer is 404 and the file is not asked for again for 5
minutes, so the UI needs a fallback for a picture that does not load. The
cache is a folder and not a table because its files can be fetched again and
should not grow database backups.

| Picture | Size | Source |
|---|---|---|
| banner | 1920 × 620 | `library_hero` |
| cover | 600 × 900 | `library_600x900_2x` or `library_capsule_2x` |
| icon | 128 to 256 px, PNG | the client icon; for games whose own is 32 to 48 px, a crop of the logo or the cover |

To add a game, copy `library_assets_full` and `clienticon` from
`https://api.steamcmd.net/v1/info/<app>` into `art.json` and look at the three
pictures. `?v=` in an address changes with the entry, so caches drop the old file.

The artwork belongs to the games' publishers. Demand does not redistribute it:
the repository and the images hold only addresses, and each panel fetches the
files at run time for its own users. `GAME_ART=off` stops that.

### Chosen by people

| Action | Who | What |
|---|---|---|
| `set_server_art` | `server.settings` on the server | the server's banner or icon |
| `set_egg_art` | admins, for eggs that are not built in | the egg's banner or icon, for all its servers without their own |

Both take `id`, `slot` (`banner` or `icon`) and exactly one of `preset` (a
design's id, `[a-z0-9-]`, up to 40), `file` or `reset`. A file is a PNG, JPEG or
WebP by its first bytes, at most 4 MB for a banner and 1 MB for an icon, and
8192 px a side; SVG is refused because it can carry scripts. It is stored as
uploaded, metadata included.

Uploads are in the table `custom_art`, so a database backup holds them. They go
when they are replaced or their server or egg is deleted. `GET /art/custom/<id>`
serves them without a session: the id is random (122 bits), shown only on pages
of that server or egg, and new with every upload.

## What Demand takes from an egg

| Egg field | Use |
|---|---|
| `docker_images` | image choices; the owner picks one (for example Java 21) |
| `startup` / `startup_commands` | start command, `{{VAR}}` replaced from variables |
| `variables` | form fields with `rules` validation, `user_viewable`, `user_editable` |
| `config.files` | files patched before every start; parsers `properties`, `yaml`, `json`, `ini`, `xml`, `file`, see below |
| `config.startup.done` | log text that marks the server as online |
| `config.stop` | stop command, or a signal such as `^C` |
| `scripts.installation` | install container, entrypoint and script, run with the data mounted at `/mnt/server` |
| `features` | UI handlers: `eula`, `java_version`, `pid_limit`, `steam_disk_space` |
| `file_denylist` | files the file manager refuses to edit |

The agent sets only the keys the egg names (`servers/patch/`), so the panel's
game settings win over edits of those keys in the file. A value keeps the type
the file has: `1234` stays a text where the game wrote one. A JSON, YAML or XML
file is patched from the second start on when only the game itself creates it,
since a game may take a file with a few keys for a whole one. A file that does
not parse stays as it is; the agent's log says why, and the server starts.

The container layout follows Wings: data in `/home/container`, user
`container`, environment `SERVER_MEMORY`, `SERVER_IP`, `SERVER_PORT`,
`STARTUP`, plus every egg variable. Placeholders such as
`{{server.allocations.default.port}}` resolve the same way.

## Overlay

An overlay is a YAML file keyed by the egg's UUID. It is optional. Eggs
without a UUID (some `PTDL_v2` exports) get one at import, derived from their
`meta.update_url`, or from name and author when there is no URL, so the same
egg keeps the same overlay across updates.

```yaml
egg: 5da37ef6-58da-4169-90a6-e683e1721247   # Paper
players:
  protocol: minecraft-slp        # one of the player query protocols below, or none
idle:
  after: 10m                     # no players for this long → sleep
save:
  - "save-all flush"             # sent before stop and before a snapshot
online_snapshot:                 # optional: allows snapshots while online
  before: ["save-off", "save-all flush"]
  after: ["save-on"]
proxy_protocol: true             # optional: the edge sends PROXY v2
proxy_config:
  file: config/paper-global.yml
  set: { "proxies.proxy-protocol": true }
wake: minecraft                  # edge wake handler, see networking.md
machine:
  min_ram: 2G
  per_player_ram: 150M
  min_disk: 4G
backup:
  exclude: ["cache/", "logs/", "libraries/"]
```

Without an overlay, defaults come from the egg's tags and images:

| Egg | Players | Wake |
|---|---|---|
| tag `minecraft`, or a Java image with `server.properties` in `config.files` | `minecraft-slp` | `minecraft` |
| Bedrock | `bedrock-ping` | `bedrock` |
| SteamCMD game | `a2s` on the query port | start from UI, bot or link |
| TeamSpeak 3 | `teamspeak` | `first-contact` |
| Mumble | `mumble` | `first-contact` |
| anything else | `none` | start from UI, bot or link |

With `players: none` the server sleeps only on a schedule or a manual stop.

## Player query protocols

| Protocol | Games | Transport |
|---|---|---|
| `minecraft-slp` | Minecraft Java | TCP, Server List Ping: count, limit, up to 12 names |
| `bedrock-ping` | Minecraft Bedrock | UDP, RakNet unconnected ping: count and limit, no names |
| `a2s` | Source and most SteamCMD games | UDP, `A2S_INFO` for the count, `A2S_PLAYER` for names |
| `palworld` | Palworld | HTTP, its REST API inside the container: `metrics` for count and limit, `players` for names |
| `satisfactory` | Satisfactory | HTTPS on the server's port, `QueryServerState`: count and limit |
| `ark-ascended` | ARK: Survival Ascended | TCP, `ListPlayers` over Source RCON: count and names |
| `teamspeak` | TeamSpeak 3 | TCP, ServerQuery `serverlist`: clients without the query clients, and the slots |
| `mumble` | Mumble | UDP, the server list ping: users and limit |
| `quake` | OpenArena, Urban Terror, World of Padman, Unvanquished, ET: Legacy, Xonotic | UDP, `getinfo` on the server's port: people without bots, and the limit |
| `factorio-console` | Factorio | the server's console: `/players online count` |
| `terraria-console`, `tshock-console` | Terraria, tModLoader; TShock | the server's console: `playing`; count and names, TShock also the limit |
| `dont-starve-console` | Don't Starve Together | the console of the main shard: a line of Lua that prints the count |

All of them are implemented. The overlay is not, so
the control plane picks the query from the egg itself
(`servers/application/players/query.rs`): Java by its `server.properties`,
Bedrock by `bedrock_server` in the start command, Steam games by the program
the start command runs:

| Program in the start command | Query port, tried in order |
|---|---|
| `srcds_run`, `hlds_run`, `srcds.exe`, Contagion, Sven Co-op, Counter-Strike 2, Project Zomboid | the server's port |
| Enshrouded | the server's port; first `QUERY_PORT` in copies of the egg that still have it |
| Unturned | the server's port, then the next one |
| 7 Days to Die | the next port, then the server's |
| Arma 3, Natural Selection 2 | the next port |
| Valheim | the next port; none while `ENABLE_CROSSPLAY` is on, since the game then answers no queries |
| Rust, ARK: Survival Evolved, DayZ, Insurgency: Sandstorm, Killing Floor 2, Squad, Conan Exiles and its Legacy version, Day of Dragons, EXFIL, ICARUS, Survive the Nights, Tower Unite, Hytale | the egg variable `QUERY_PORT` |
| V Rising | the egg variable `VR_QUERY_PORT`, or `QUERY_PORT` with BepInEx |

The other protocols belong to the games of the first table, also known by their
start command. Every other game has no query, Velocity and TeamSpeak 6 among them:
its count stays unknown. A game joins the tables only when its answer is known to
carry the real count, because an empty server is put to sleep.

### How sure each count is

| Game | Checked against | Source | What leaves the count unknown |
|---|---|---|---|
| Factorio | server 2.1.28 with the egg's image and start command, empty; no client was available, so the count with players is from the wiki | [console commands](https://wiki.factorio.com/Console) | |
| Terraria | server 1.4.6.2, the same way, with none, one and two connected test clients | the texts `CLI.NoPlayers`, `CLI.OnePlayerConnected` and `CLI.PlayersConnected` in the server | `language=` in `serverconfig.txt` other than English |
| tModLoader | not run; it leaves vanilla's command as it is | [its changes to `Main.cs`](https://github.com/tModLoader/tModLoader/blob/1.4.4/patches/tModLoader/Terraria/Main.cs.patch) | the egg's `LANGUAGE` other than 1 |
| TShock | server 6.2.1 from its official image, run in the egg's image, with none and two test clients | [`ListConnectedPlayers`](https://github.com/Pryaxis/TShock/blob/general-devel/TShockAPI/Commands.cs) | |
| OpenArena | the egg's server with two bots and no people: `g_humanplayers` was 0 | the answer itself | |
| ET: Legacy | the egg's server, empty | the answers themselves | |
| Urban Terror, World of Padman, Unvanquished, Xonotic | not seen with players; they answer the same query | the query's code in the agent | |
| Mumble | server 1.5.915, the egg's image and start command, with none and one test client | [`Server::handlePing`](https://github.com/mumble-voip/mumble/blob/master/src/murmur/Server.cpp) | `allowping=false` |
| TeamSpeak 3 | server 3.13.9, the egg's image and start command, with query clients only; no voice client was available | the ServerQuery manual in the server's `serverquerydocs` | no `SERVERADMIN_PASSWORD`: a guest may not see who is online (error 2568); `raw` missing in `QUERY_PROTOCOLS_VAR` |
| Palworld | a fake built from the documentation | [REST API](https://docs.palworldgame.com/category/rest-api) | `REST_API_ENABLED` off, no admin password |
| Satisfactory | a fake built from the documentation | [HTTPS API](https://satisfactory.wiki.gg/wiki/Dedicated_servers/HTTPS_API), a copy of the `DedicatedServerAPIDocs.md` that comes with the game | a password for joining without `SERVER_API_TOKEN` |
| ARK: Survival Ascended | a fake built from what others read; there is no official description of the answer | [`ListPlayers`](https://ark.wiki.gg/wiki/Console_commands), [a server manager that reads it](https://github.com/azixus/ARK_Ascended_Docker/blob/master/scripts/manager/manager.sh), [Source RCON](https://developer.valvesoftware.com/wiki/Source_RCON_Protocol) | any line that is not the next player or `No Players Connected` |
| Don't Starve Together | fake output; the Lua was read against the game's scripts | [`shard_players`](https://github.com/taichunmin/dont-starve-together-game-scripts/blob/master/components/shard_players.lua), which adds up all shards, and [`GetPlayerClientTable`](https://github.com/taichunmin/dont-starve-together-game-scripts/blob/master/networking.lua) for people who still choose a character | the world is not loaded yet |

Decisions behind them:

- **Palworld** calls RCON deprecated and about to stop working, and it cuts names with
  letters beyond ASCII ([RCON](https://docs.palworldgame.com/api/rcon)), so the REST API is asked. The built-in egg got
  the settings `REST_API_ENABLED` (on for new servers) and `REST_API_PORT`; a server from
  before them keeps the API off until its owner turns it on, and the Players tab says so.
- **Satisfactory**'s documentation asks other programs to use an API token. The egg has the
  setting `SERVER_API_TOKEN` for it. Without one the agent signs in as a player without a password,
  which works while the server has none for joining, and drops the sign-in after the
  answer.
- **Factorio** needs no RCON, which the egg leaves off. `/players` is not a script
  command: it asks for no confirmation and keeps achievements.
- Ports that answer to a password (Palworld's API, RCON, ServerQuery) are never published
  on the machine ([servers.md](servers.md)). The agent gets the name of the variable with the password, reads
  the value from the container and does not log it.

### Asking on the console

The agent types the command into the server's console every 30 s and reads the
lines that follow. The question and its answer are taken out of what the console
page shows; the game's own log files still have them.

Joins and leaves in the log are not counted. On TShock a chat message with a line break
prints a line of its own, so a player could write `Bob has left.` and empty a full
server; a restarted agent would also have missed lines. An answer can be forged the same way, but the game's
own answer comes too. The agent listens for one more second, and two answers that differ
leave the count unknown. An answer has to be the whole line, so ordinary chat never is one.

## Voice servers and companions

Voice servers are eggs like any game: TeamSpeak 3, TeamSpeak 6 and Mumble
import from `pelican-eggs/voice`. They are small, so they fit two ways:

- **On their own**, with the same sleep and wake rules. The `first-contact` wake
  handler starts the server on the first UDP packet or TCP connection; the
  client's first attempt fails and the next one connects.
- **As a companion** of a game server: it starts and sleeps together with the
  game, on the same machine, and does not count towards a limit's
  `max_running`.

```yaml
server: minecraft-paper
companions: [teamspeak3]
```

## Memory sizing

The UI warns when the chosen machine has less memory than `machine.min_ram`
plus the agent's budget. `SERVER_MEMORY` equals the server's own allocation,
never the whole machine; the container's memory limit adds headroom for what
the JVM needs beyond the heap: 15 % up to 2 GiB, 10 % up to 4 GiB, 5 % above,
as in Pterodactyl Wings, but never less than the tier below gives at its top. Placement counts the limit, not the allocation. When a machine
runs one server, the allocation is the machine's memory minus the agent and
OS reserve; with more, each server gets its configured share. Java eggs size
the heap from the container limit (`-XX:MaxRAMPercentage=95`), so without
the headroom the kernel kills the game once players load chunks.
