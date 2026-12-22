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

Demand ships 175 eggs in `crates/control/eggs/`: 28 for Minecraft (servers,
loaders, modpacks, proxies), 144 for other games and 3 voice servers, copied from
`pterodactyl/panel` and `pelican-eggs/*`; `eggs/NOTICE.md` lists each file's
source commit, the MIT notice and the two eggs whose installers needed a fix. They are compiled into the binary and
upserted on every start, so an update arrives with a Demand release.

| Origin | Set by | Edit | Remove |
|---|---|---|---|
| `builtin` | start-up seed | no | no |
| `imported` | URL or file import | yes | yes |
| `copy` | **Duplicate** on an egg's page | yes | yes |

An egg joins the catalogue when its runtime and installer images exist and its
download sources answer. Eggs that fail this are left out and can still be imported:
Folia, Waterfall, Mohist, Bannerlord, Portal Knights, Sponge, Nukkit and PocketMine among them, whose
download addresses had moved or did not answer in December 2026. Not every
game was started before it was added; one whose install fails shows the installer's log.

An admin changes a built-in egg by duplicating it: the copy gets a new UUID,
the name `<name> (copy)` and no `meta.update_url`, so imports and updates of
the original never overwrite it. `/games/[id]/edit` edits the copy's source
(JSON or YAML) in place; the egg's UUID stays pinned to the stored one. An
import or seed never replaces an egg of another origin with the same UUID.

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
| `config.files` | files patched before start; parsers `properties`, `yaml`, `json`, `ini`, `xml`, `file` |
| `config.startup.done` | log text that marks the server as online |
| `config.stop` | stop command, or a signal such as `^C` |
| `scripts.installation` | install container, entrypoint and script, run with the data mounted at `/mnt/server` |
| `features` | UI handlers: `eula`, `java_version`, `pid_limit`, `steam_disk_space` |
| `file_denylist` | files the file manager refuses to edit |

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
  protocol: minecraft-slp        # minecraft-slp | a2s | rcon | log-regex | none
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
| TeamSpeak 3 | `ts3-serverquery` | `first-contact` |
| Mumble | `mumble-ping` | `first-contact` |
| anything else | `none` | start from UI, bot or link |

With `players: none` the server sleeps only on a schedule or a manual stop.

## Player query protocols

| Protocol | Games | Transport |
|---|---|---|
| `minecraft-slp` | Minecraft Java | TCP, Server List Ping: count, limit, up to 12 names |
| `bedrock-ping` | Minecraft Bedrock | UDP, RakNet unconnected ping: count and limit, no names |
| `a2s` | Source and most SteamCMD games | UDP, `A2S_INFO` for the count, `A2S_PLAYER` for names |
| `rcon` | games with Source RCON | TCP, a command the overlay names |
| `ts3-serverquery` | TeamSpeak 3 | TCP, ServerQuery `clientlist`, query clients excluded |
| `mumble-ping` | Mumble | UDP, the server's ping packet carries the user count |
| `log-regex` | games that log joins and leaves | the agent's log stream |

Implemented: `minecraft-slp`, `bedrock-ping` and `a2s`. The overlay is not, so
the control plane picks the query from the egg itself
(`servers/application/players/query.rs`): Java by its `server.properties`,
Bedrock by `bedrock_server` in the start command, Steam games by the program
the start command runs:

| Program in the start command | Query port, tried in order |
|---|---|
| `srcds_run`, `hlds_run`, Sven Co-op, Counter-Strike 2, Project Zomboid | the server's port |
| Unturned | the server's port, then the next one |
| 7 Days to Die | the next port, then the server's |
| Arma 3 | the next port |
| Valheim | the next port; none while `ENABLE_CROSSPLAY` is on, since the game then answers no queries |
| Rust, ARK: Survival Evolved, Enshrouded, DayZ, Insurgency: Sandstorm, Killing Floor 2, Squad | the egg variable `QUERY_PORT` |
| V Rising | the egg variable `VR_QUERY_PORT`, or `QUERY_PORT` with BepInEx |

Every other game has no query, Palworld, Satisfactory, ARK: Survival Ascended,
Factorio, Terraria, Velocity, TeamSpeak and Mumble among them: its count stays
unknown. A game joins the table only when its answer is known to carry the
real count, because an empty server is put to sleep.

## Voice servers and companions

Voice servers are eggs like any game: TeamSpeak 3, TeamSpeak 6 and Mumble
import from `pelican-eggs/voice`. They are small, so they fit two ways:

- **On their own**, with the same sleep and wake rules. The `first-contact` wake
  handler starts the server on the first UDP packet or TCP connection; the
  client's first attempt fails and the next one connects.
- **As a companion** of a game server: it starts and sleeps together with the
  game, on the same machine, and does not count towards the library's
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
as in Pterodactyl Wings, but never less than the tier below gives at its top. Placement counts the limit, not the allocation. When a library
runs one server, the allocation is the machine's memory minus the agent and
OS reserve; with more, each server gets its configured share. Java eggs size
the heap from the container limit (`-XX:MaxRAMPercentage=95`), so without
the headroom the kernel kills the game once players load chunks.
