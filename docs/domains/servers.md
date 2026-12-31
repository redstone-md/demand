# Servers and room

## Entities

| Entity | What it is |
|---|---|
| `Server` | one game world: an egg, variables, chosen image, data, snapshots, schedule |
| `Limit` | an optional "at most N of these at once" over some servers |
| `Allocation` | a public port on the edge that a server answers on |
| `Snapshot` | a point-in-time copy of a server's data in storage |

Servers on one machine share its memory by themselves, see [Room](#room).

## In the console

The `servers` module (`crates/control/server/servers`) stores servers and
their settings, places each on one of its owner's machines and starts it
there through the agent.

| Page | What it does |
|---|---|
| `/servers` | the viewer's servers, newest first, 24 a page |
| `/servers/new` | pick a game from the catalogue, searchable |
| `/servers/new/in/[game]` | pick the server program of a game with several, such as Minecraft |
| `/servers/new/in/[game]/packs` | modpacks for Minecraft, see [modpacks.md](modpacks.md) |
| `/servers/new/[egg]` | every setting of the new server, by category |
| `/servers/[id]` | overview: phase, why it crashed, address, details, game settings at a glance |
| `/servers/[id]/players` | who plays now; whitelist, operators and bans of Minecraft Java |
| `/servers/[id]/files` | the server's files: browse, edit, upload, rename, delete |
| `/servers/[id]/properties` | `server.properties` of a Minecraft Java server as typed settings |
| `/servers/[id]/plugins` | plugins or mods: installed files, the Modrinth or uMod catalog, installs and updates |
| `/servers/[id]/launcher` | the players' launcher, Minecraft Java only, see [launcher.md](launcher.md) |
| `/servers/[id]/saves` | several worlds of one server and the map catalogue, see [saves.md](saves.md) |
| `/servers/[id]/voice` | channels and people of a TeamSpeak 3 server, instead of players, mods and saves, see [voice.md](voice.md) |
| `/servers/[id]/settings` | name, runtime image, memory, machine, port and sleep; deletion |
| `/servers/[id]/game` | the egg's variables; those the owner cannot edit are read-only |

The tabs of a server are separate routes, so each has its own address and
works without JavaScript. General settings and game settings save separately
(`update_server`, `update_server_variables`); the create form checks both at once.

A server belongs to the user who created it. Admins see everyone's servers in the
list and can open and change any; other users see their own and those shared with
them, and get a 404 for the rest, as for a missing one.

The list has a search by the server's, the game's or the owner's name and filters by
owner (own or others'), state and game. They are in the address: `q`, `whose`, `state`,
`game` and `page`. The search is hidden while there are fewer than four servers, all own.

Settings are checked on the server, whatever the form sends:

| Setting | Rule |
|---|---|
| Name | 1 to 48 characters |
| Image | one of the egg's `docker_images`; an egg with one image needs no choice |
| Memory | 256 to 262144 MiB; becomes `SERVER_MEMORY`; the container limit adds headroom (see [Memory sizing](games.md#memory-sizing)) |
| Machine | *Pick automatically* (default), or one of the owner's machines |
| Port | 1024 to 65535, free among the servers on the same machine; becomes `SERVER_PORT`. Games that need more ports get them too, see [Ports](#ports) |
| Sleep after | 0 to 1440 minutes without players, default 10; 0 never stops the server |
| Restart after a crash | off; see [Lifecycle](lifecycle.md#restart-after-a-crash) |
| Variables | the egg's Laravel `rules`, checked by `Variable::check` in `demand-eggs` |

### Ports

Many games need more than one port: Steam's server list, voice, a companion app
or downloads. `servers/domain/ports.rs` works them out, and the agent publishes
them on the machine for TCP and UDP beside the server's own:

| Source | Example |
|---|---|
| egg variables that end in `PORT` | `QUERY_PORT` of Rust, `RELIABLE_PORT` of Satisfactory |
| a fixed distance from the server's port, for a few games | Valheim +1 and +2, ARK +1, Multi Theft Auto +123 |
| ports the owner opens under Settings → Address, up to 20 (`servers.own_ports`) | 24454 for Simple Voice Chat, 24455 for Plasmo Voice, 8100 for BlueMap |

A port the owner opens has the same number in the container, on the machine and
on every bridge, so the mod has to be set to it. Plasmo Voice uses the game's
port while its `port` is 0, which fails behind a bridge that listens on another
one: give it a port of its own. A running server gets a new port at its next
start; bridges open it at once. It is refused when the machine or a bridge that
would carry it has it in use.

Ports for administration (RCON, telnet, SSH, metrics, Palworld's REST API, TeamSpeak's ServerQuery)
stay inside the container, because their eggs often come with a known password.
A published port with the same number is refused.

- A new server gets the game's usual port, `port` in `eggs/settings/<file>.yaml`
  (25565 where that names none), and the egg's defaults for the others. Those that
  one of the owner's servers uses are moved up, and a required port the egg leaves
  empty is filled in. Never proposed are the panel's own 8080 and 8443, and numbers the game
  uses inside its container.
- A new server *Only in the cloud* has a machine of its own, so there only ports in
  use at the entrance are moved up. The form names that port when it differs from
  the one it proposes; ports the owner did not change follow it.
- Saving a port that another server or a bridge on the machine uses is refused
  under the field that sets it. Automatic placement skips such a machine.
- An extra port that another program on the machine holds is left out with a
  line in the agent's log; the server still starts.
- The settings name the extra ports next to the server's, since a firewall in
  front of the machine has to let them in too. Clouds open 1024 to 65535.
- The [entrance](moves.md#the-entrance) and bridges on other machines
  relay the extra ports too, for TCP and UDP. Any other bridge on the
  game's own machine leaves them to the game's container.

### Power

Every tab of a server shows Start, or Stop and Kill, while its machine is
connected (`power_server`). The phase comes from the agent and lives in
memory, not in the database:

| Badge | Meaning |
|---|---|
| No machine | the server is not placed yet |
| Machine offline | its machine has no session |
| Waking machine | its cloud machine is starting; the start is queued |
| Stopped, Installing, Starting, Online, Stopping, Failed | the phase the agent last reported |

Every tab of a server reloads every 3 seconds while the server installs, starts or
stops, and every 30 seconds otherwise. A failed start shows the exit code and
the last console line. Its address is shown as the machine's name and the port.

### Load

While a server runs, its overview shows what it uses, with the last ten minutes of each measure, and the console's
rail shows the current figures (`components/servers/usage/`):

| Figure | Meaning |
|---|---|
| CPU | 100% is one whole CPU, as in Pterodactyl; the total is that of the machine |
| Memory | without the file cache, against the limit where the kernel kills the server; red from 95% on |
| Disk | the size of the server's files, and what is free on the machine's disk |
| Disk I/O, Network | bytes per second in each direction |

The agent measures every 3 s ([compute.md](compute.md#container-runtimes)). The control plane keeps the last 200
measurements of a running server in memory (`machines/application/live/usage.rs`), so they are gone after a restart of
either side. The browser polls `read_usage` every 3 s while the tab is visible and sends the time of its last point
to get only newer ones; whoever may see the server may read it. An agent without `FEATURE_SERVER_USAGE` sends
nothing, and the overview asks to update it.

### Crashes

When a server fails, a notice above its overview says the reason in plain
words, what to do, the evidence and whether Demand restarts it, with one
button that leads to the fix. **Details**, and the "Last crash" row beside the
console at any time, open the last crashes; whoever may read the console also
sees the last console lines there. `crashes::domain::diagnose` reads the reason, first match
wins:

| Reason | Read from |
|---|---|
| Out of memory | the kernel killed the process (`OOMKilled` of Docker or Podman), `OutOfMemoryError`, no memory for the Java heap |
| Disk full | "No space left on device" |
| EULA | "You need to agree to the EULA" |
| Wrong Java version | `UnsupportedClassVersionError` and the messages of Paper, Forge and Fabric; the needed version when named |
| Port in use | "Failed to bind to port", "address already in use" from the game or Docker |
| Missing startup file | "Unable to access jarfile", exit code 127 with "not found" |
| Mod or plugin | loader errors of Forge, NeoForge, Fabric, Bukkit |
| Unknown | anything else: the exit code and the log |

An agent older than this reports no crashes; the overview then shows its one
line of error and asks to update the agent.

### Sleep on idle

A server that is online with nobody playing for its **Sleep after** minutes
stops by itself, through the same stop as the Stop button, so a cloud machine
goes to sleep with its last server (see [Lifecycle](lifecycle.md#sleep-on-idle)).

| Part | Behaviour |
|---|---|
| Counting | the agent asks the game every 30 s while it is online: Minecraft, Steam games that answer A2S, and ten more games ([games.md](games.md#player-query-protocols)) |
| Other games, or a failed query | no count is sent; the count is unknown and the server never stops for being empty. The forms show the sleep settings only for games with a query |
| Timer | `lifecycle` checks every 15 s; the clock starts at the first count of 0 after the server is online and resets on any player, on an unknown or stale (over 90 s) count, and on a restart of the control plane |
| Stop | written into the console as a `system` line by *Demand*: "stopped the server after 10 min without players" |
| Overview | players as "3 / 20 online", "—" while unknown, and "Sleeps in 7 min" while empty |
| Console rail | the agent's count and names first; the console's joins and leaves fill in for other games and for names past Minecraft's 12-name sample |

### Players

The **Players** tab (`/servers/[id]/players`, `server.view`) shows the agent's
last count, the limit and the names the game gives. Without names or a count it says
why: the game reports none, crossplay is on, a setting the query needs is missing, the
agent is too old, or the game has not answered.

Minecraft players are shown with the head of their skin; players of other games
with a letter. `/heads/<name>?id=<uuid>` serves a 64x16 picture of all sides of
the head and its hat to signed-in users, so a browser calls no other site. The
control plane (`server/heads`) looks a skin up like this:

- An account's id (version 4) is asked for directly. For the made-up ids of an
  offline-mode server (version 3), and where only a name is known, the account
  of that name is looked up first.
- Bedrock players (a leading dot, or an id that starts with zeros), players
  without an account and accounts without a skin get a drawn head that is the
  same for a name every time.
- Heads, and the skins they were cut from, are kept in `ART_CACHE_DIR/heads` (at most 8192 files) and asked for
  again after a day, names after 7 days, "no such player" after 12 hours. An
  old head is shown while the new one is fetched.
- At most 4 lookups run at once, 120 in a burst and then 0.8 a second. After a
  refusal or a failure Mojang is left alone for a minute. A picture waits 1.8 s
  at most, then the drawn head is served.
- Only `api.mojang.com`, `sessionserver.mojang.com` and `textures.minecraft.net`
  are asked. `PLAYER_HEADS=off` stops it, and every head is drawn.

Minecraft Java servers also show the whitelist, operators and bans, read from
`whitelist.json`, `ops.json` and `banned-players.json` through the agent's file
requests (`read_player_lists`; needs `server.console` or `server.settings`).
`manage_player` changes them:

| Server | How | Needs |
|---|---|---|
| Online | the game's own console commands: `whitelist add`, `op`, `ban`, `kick` and their opposites. The panel then reads the file for up to 6 s and reports an error if it did not change, for example because Mojang knows no such player | `server.console` |
| Stopped | removing only, in the file. Adding needs the player's UUID, which the running game looks up; Demand does not ask Mojang | `server.settings` |
| Starting or stopping | nothing: the game is reading or writing the files | |

A server that switched its online mode holds two ids for one name. The lists show
such a name once with the number of entries. Removing it removes all of them:
the console command takes the one the game knows, the rest goes from the file.
The whitelist is then reloaded; operators and bans have no such command, so the
game forgets their rest at its next start.

A name is 1 to 16 letters, digits or `_`, with an optional leading dot for
Bedrock players behind Geyser; a ban's reason is one line without control
characters. Both are checked by the control plane, so neither can carry a
second command or a selector such as `@a`.

### Console

The **Console** tab shows what the server printed and, while it is online,
takes one-line commands (`send_console`, up to 1000 characters). The agent
strips terminal colours, keeps the last 500 lines of each server and sends
them to the gateway as `ConsoleOutput`; commands reach it as `ConsoleInput`
and are written to the container's stdin.

The control plane keeps the last 500 lines per server in memory, with the
machine's connection (`machines/application/console.rs`). Each line carries
the time the control plane received it and a kind: `output` (the game),
`command` (a command sent from the panel, with who sent it) or `system`
(Start, Stop and Kill with who pressed them, and every phase change, with the
failure detail). volt.rs serves server-sent events only to its dev server, so
the browser polls `read_console` every second while the tab is visible,
passing the session and line number of its last answer. A failed poll keeps
what is shown, waits 1, 2, 5, then 10 seconds, and the next answer replaces
the lines. A new agent session restarts the numbering: the agent sends its
kept lines again and the browser replaces what it shows. The agent queues at
most 64 messages for the session and drops the rest: a reconnect or a slow
gateway costs live lines, not agent memory, and the next session gets the
kept lines. The gateway keeps lines only for servers the agent reported.
Nothing is written to disk; lines printed while the machine was offline are
lost.

The browser keeps up to 5000 lines per open server
(`components/servers/console/`):

| Part | Behaviour |
|---|---|
| Lines | split into time, level and message for vanilla, Paper, Spigot, Fabric, Forge and proxy formats (`line-parser.ts`); level pills: INFO blue, WARN amber, ERROR, SEVERE and FATAL red, others grey; a virtualised list ([TanStack Virtual](https://tanstack.com/virtual)) whose rows wrap |
| Colours | ANSI SGR (16, 256 and 24-bit colours, bold, italic, underline) and § codes, hex `§x` included; other escapes are dropped; near-black text turns white on the dark surface; output is never read as HTML |
| Filter | case-insensitive text and level chips (All, Warnings, Errors) over the plain text |
| Download | the whole buffer as `<server>-console.log`, `[ISO time] text` per line, without codes |
| Scrolling | stays at the end within 32 px of it; after scrolling up a button counts the new lines |
| History | 20 commands per server in local storage, newest first, without duplicates; the arrow keys walk it |
| Suggestions | history that starts with the input, players whose name starts with the last word, then common commands; Enter or Tab takes one without sending |
| Rail | address (machine name and port), version (the egg's version variable), players, status, uptime since the control plane saw the server come online, age of the machine's last message (green under 15 s, amber under 45 s), and [what the server uses](#load) |

The rail shows the agent's player count when it has one (see
[Sleep on idle](#sleep-on-idle)); otherwise it reads players from the console:
joins, leaves and the answer to `list`, which also gives the maximum. Player
actions put `msg`, `kick` or `op` into the command field to check and send.

### Files

The **Files** tab (`/servers/[id]/files`) shows the server's data directory on
its machine (`<data_dir>/servers/<id>`, the container's `/home/container`), one
folder at a time; `?path=` names the folder, so every folder has its own
address and the breadcrumbs are links. Text files up to 1 MiB open in an
editor (`read_file`, `save_file`); uploads go into the shown folder and replace
a file of the same name, up to 100 MiB (see below);
folders are created, entries renamed within their folder and deleted, folders
with everything in them, after a confirmation (`make_folder`, `rename_file`,
`delete_file`). Each action checks that the viewer may see the server.

One request holds 8 MiB, so the browser sends a file in parts (`upload_part`),
which the agent puts together in `.demand/uploads/`. `finish_upload` then moves
it into place: the old file is moved aside, the new one takes its place, and
only then the old one is deleted, so a running game never reads half a file. A
folder or a link of that name is refused. `discard_upload` drops an upload that was given up, and one
nobody finished is deleted a day later, when the next one starts. Saves arrive
the same way. `upload_file` and `upload_plugin` take a file of just under
8 MiB in one request, for API clients.

Every operation is one `FileRequest` to the agent with a request id, answered
by a `FileReply` with the same id. The control plane keeps the open requests
by id with the machine they went to (`machines/application/requests.rs`):
an answer from another machine is dropped, a request fails after 10 seconds,
and all of a machine's requests fail at once when its connection ends. A
machine that is offline gets nothing and the tab says so.

The agent resolves each path through a handle on the data directory
(cap-std, `openat2` with `RESOLVE_BENEATH` on Linux): absolute paths, `..`
and symbolic links that lead outside it are refused, even a link the game
creates while the request runs. Links are listed but not followed. Files and
folders the agent creates take the owner of the data directory, the game's
user (uid 988). The control plane also refuses `.` and `..` parts and names
with slashes before asking.
Whole folders change through five more operations (`FEATURE_FILE_TREES`,
`crates/agent/src/servers/trees`), which refuse paths that go through a link:

| Operation | Rule |
|---|---|
| `MovePaths` | all moves or none; a failed step undoes those before it. No start and no backup of the server runs meanwhile |
| `CopyPath` | built under a hidden name, then renamed; links are left out; refused when the disk has no room |
| `UnpackArchive` | a ZIP from the data directory or a file server into a new folder. An entry that points out of the archive refuses all of it; links are skipped; size and count are limited by what really comes out |
| `MeasurePaths` | bytes and the time of the newest file |
| `AppendFile` | the next part of an upload, at the offset it belongs to |

Listing a server that never started shows an empty folder; a folder shows at
most 5000 entries.

### Minecraft EULA

Eggs with the `eula` feature (the Minecraft Java eggs) show **I accept the
Minecraft EULA**, with a link to https://aka.ms/MinecraftEULA, on the create
form and under General in the settings; it is off by default and stored as
`servers.eula_accepted`. Once it is on, every start sends a patch that writes
`eula=true` to `eula.txt`. Without it a start, a wake or a bridge knock is
refused with "Accept the Minecraft EULA … in the server's settings first", so
no machine is created for a server that could not run.

### Properties

Minecraft Java servers get a **Properties** tab (`/servers/[id]/properties`)
that edits `server.properties` as typed settings. A server counts as Minecraft
Java when its egg patches `server.properties` with the `properties` parser and
has the `eula` or `java_version` feature or a Java image; Bedrock eggs, whose
file has the same name, and proxies have no tab. It is a tab of its own rather
than part of Settings: Settings saves Demand's own columns with a form that works
without JavaScript, while this editor reads and writes a file on the machine
and needs the machine online.

The file is read with `read_properties` when the tab opens and written with
`save_properties`, both through the agent's file requests:

- Seven sections with a count of their unsaved changes: Server list, Gameplay,
  World, Distance, Who can join and Network hold typed settings; All other keys
  lists the rest to edit, add, remove and restore. The search finds a setting by
  its name, explanation or key in any section. Values are a draft over the file
  until Save.
- The message of the server list is typed in its colours in a copy of the game's
  entry. It has two lines, as the game shows. Centre and right alignment become
  leading spaces, counted from the widths of the game's default font; spaces in a
  file are read back the same way. The codes can be edited as text too.
- `server-icon.png` is cut from any picture in the browser. The control plane
  takes only a 64x64 PNG of up to 256 KiB and writes it with the other changes.
- A style (With friends, Public, Hardcore, Creative) shows what it would change,
  then puts it into the draft. Locked keys and keys the version lacks stay.
- Keys the egg writes before every start (`server-port`, `query.port` for Paper)
  are read-only: the port comes from the server's settings.
- Minecraft 1.21.2 removed `spawn-animals` and `spawn-npcs`; 25w35a (1.21.9)
  turned `pvp`, `allow-nether` and `spawn-monsters` into game rules, renamed to
  snake case in 1.21.11 (`pvp`, `allow_entering_nether_using_portals`,
  `spawn_monsters`). When a written file lacks one of these keys the field is
  hidden and the section names the game rule instead. A file the game never
  wrote shows every field.
- Save shows every change with its old and new value, secrets masked. The control plane then reads the file again, refuses if its
  SHA-256 differs from the one the tab loaded, applies the changes
  (`servers/application/properties`) and writes it back. Changed keys are
  rewritten in place at their last occurrence, new keys appended, removed keys
  dropped everywhere; comments, blank lines, order, the text of untouched
  entries, line endings and the final newline stay. Non-ASCII characters such
  as `§` are written as `\u00A7`.
- The agent replaces the file in place: it has no rename over an existing
  file, so the write is not atomic.
- While the server runs, a saved change asks whether to restart now: the game
  reads the file only at start.

**Restart**, beside Stop, stops the server, waits for the backup after it if the
server takes one, and starts it again. The panel does this by itself, so the page
can be closed; Start, Stop or Kill meanwhile calls it off. Minecraft players
[wait at the bridge](bridges.md#restarts-crashes-and-moves).

Changes to the image, memory, port and game settings apply at the next start.
A server's files [move with it](moves.md). Deleting a
server whose machine is offline leaves its files on that machine.

### Plugins and mods

The **Plugins** tab (**Mods** on mod loaders) is the `plugins` module
(`crates/control/server/plugins`). The server's software comes from its egg's
name and decides the folder and the Modrinth loaders it accepts; the accepted
list filters the search, the version lists and the final check before an
install.

| Software | Folder | Loaders |
|---|---|---|
| Paper | `plugins/` | paper, spigot, bukkit |
| Purpur | `plugins/` | purpur, paper, spigot, bukkit |
| Spigot, Bukkit | `plugins/` | spigot, bukkit |
| Folia | `plugins/` | folia |
| Fabric | `mods/` | fabric |
| Quilt | `mods/` | quilt, fabric |
| Forge | `mods/` | forge |
| NeoForge | `mods/` | neoforge |

Rust servers have plugins from uMod instead: [rust-plugins.md](rust-plugins.md).

Vanilla Minecraft, proxies and other games show a "not supported" state with links to
the viewer's servers that are supported. The game version is the egg's
`MINECRAFT_VERSION`, `MC_VERSION` or `VANILLA_VERSION` when it names a release;
for `latest` on Paper, Purpur and Folia it is read from `version_history.json`
or the newest `versions/<version>/` folder. When it stays unknown, only the
loader is checked and the tab says so.

**Installed.** The agent lists the folder; files ending in `.jar` are enabled,
`.jar.disabled` disabled. It hashes them with SHA-1 (`HashFiles`), and the
control plane keeps the digests by name, size and modification time, so only
changed jars are hashed again. `POST /v2/version_files` identifies them;
jars Modrinth does not know are *manual*. `POST /v2/version_files/update` with
the accepted loaders and the game version gives the newest version; it is an
update only when its id differs and it was published later. If Modrinth cannot
be reached, the files are listed without names and updates.

**Catalog.** `GET /v2/search` with facets: the project type, not client-only,
the loaders as one OR group, the chosen category, and the game version unless
*Show incompatible* is on. 12 results a page, loaded as the list scrolls.

**Install.** The dialog lists every version for the accepted loaders and marks
those made for the server's game version. With no version named, an install
takes the preferred version, else the newest for the game version, else the
newest. Required dependencies with a project are added (their pinned version
if it runs here, else the newest compatible), one per project. One the server
has already stays as it is when it is on and made for the game version: a newer
one can need a newer loader. A dependency that cannot be resolved stops the install. The control plane refuses a version whose loaders the server
cannot load or that belongs to another project, client-only projects, and file
names that are not one plain path segment. Each install is a background job
the page polls every second; installs on one server run one after another.

For each file the agent gets a `DownloadFile`: it fetches only over HTTPS from
`cdn.modrinth.com`, redirects included, at most 256 MiB, into a hidden
`.<name>.part` file next to the target, checks the SHA-512 (SHA-1 when that is
all there is), deletes the project's older file and renames the download into
place. A failed check deletes the download. The exact version already present
is left alone. The control plane waits up to 10 minutes for the answer.

**Enable, disable, remove, upload.** Disabling renames `X.jar` to
`X.jar.disabled` and back; the server loads the change at its next start.
Remove deletes the file. Uploads take `.jar` files up to 100 MiB, one at a
time, the way the file manager does.

Modrinth is called only from the control plane, with the User-Agent
`redstone-md/demand/<version> (github.com/redstone-md/demand)` and a 15 s
timeout. It follows `X-Ratelimit-Remaining` and `X-Ratelimit-Reset`, waits for
the reset after a 429 and tries once more. Searches are cached for two
minutes, other answers for ten, lookups by hash per hash. Owners and admins of
a server may use every action of the tab.

### Automatic placement

New servers are placed automatically unless a machine is picked. Such a server
gets its machine at the first start and remembers it: the next start goes there
again, and only when there is no room, or the machine is offline, to another one,
which gets its files first
([lifecycle.md](lifecycle.md#where-a-server-starts)). Own machines come first,
at price 0 ([compute.md](compute.md#own-machines-for-automatic-placement));
otherwise it is the cheapest x86 machine type, across the owner's cloud accounts
whose credits are not used up, with room for the server's memory and 512 MiB for
the system, created with a 16 GB disk, or 40 GB for a game Steam installs. The backup is restored before the start.
One wake at a time runs.

**Only in the cloud** leaves the owner's own machines out: every start goes to a cloud machine, even with room at
home, and a server that is on an own machine moves at its next start. Only the owner, or someone who manages their
clouds, can choose it. From then on whoever may start the server creates its machine, at the owner's cost; a
[bridge](bridges.md#wake-on-connect) still needs its own switch.

Switching a server on a chosen own machine to automatic keeps it there. On a
cloud machine the owner created, the server is placed anew, because an automatic
server's cloud machine is deleted with it.

With the idle policy `sleep` the machine sleeps and wakes with the server;
with `release` (the default in a cloud when a backup target is set) it is deleted with its
disk after a verified backup when the server idles, and the next start places
the server again. Deleting the server deletes a cloud machine first: if that
fails, the server stays so the delete can be retried; an own machine is never
deleted. Switching an automatic server to a chosen machine, or to none, keeps
the cloud machine, and so does deleting it while another server also runs
there; delete the machine from Clouds when its files are no longer needed. A
server whose machine was already deleted from Clouds deletes without error. A
later memory increase does not resize the machine yet.

The server forms show the machine that would be picked for the memory typed,
its hourly price while playing ("Your machine X, free" for an own machine), the monthly price of its disk while it sleeps,
the cost at 3 hours of play a day, and how many hours of play the entered
credits last.

Eggs carry no artwork, so the console draws a game's icon and banner from its
name (a genre icon) and egg id (a stable hue); see `components/games/game-art.tsx`.

Variables the egg marks `user_viewable: false` or `user_editable: false` are
not taken from the form: they keep their stored value, or the egg default on a
new server. Pages never receive stored variable values; the forms show only the
variables the egg lets owners see. Each tab saves only its own columns, so two
tabs saved at once do not overwrite each other, and saving a deleted server is a 404. `rules` the checker does not know pass, so an egg with an exotic
rule still works. A `regex:` rule that the Rust engine cannot compile (look-around,
back-references) is skipped the same way.

The server keeps the egg's id. If an admin removes the egg from the catalogue,
the server stays, and its settings are read-only until the egg is imported
again.

## Room

The machines of an owner are one pool: any of them with the agent can host, and
an automatic server runs wherever there is room. Every machine shares its memory
between its servers by itself; there is nothing to set up. The code is `crates/control/server/room`.

Every start goes through `RoomService::start`: the Start button, the HTTP API and
MCP (the same action), a player's knock on a bridge, and the wake of an on-demand
server. The machine is the implicit group. A [limit](#limits) is an optional
extra count over it, and one plan (`domain/plan.rs`)
answers both which machine it is and what must make room there.
Decisions are made one at a time, and a start holds its place until the agent
reports it, so two starts at once never take the same memory.

### Admission on start

A machine's room is its total memory less 512 MiB for the system, 448 with Podman. Each server
counts with its container's limit, from waking until it is offline. A server that
is alone always starts, however large. One whose machine is offline holds
nothing: it cannot be seen or stopped.

Where a start looks for room, in this order:

1. The server's own machine, if it fits there beside what runs.
2. For a server with automatic placement: another own machine with room, moved
   as [lifecycle.md](lifecycle.md#where-a-server-starts) describes.
3. The machine where the fewest empty servers have to sleep for it, its own
   first. A server that is stopping already is waited for instead of moving.
4. A new cloud machine, with the same rights and budgets as any other.

Making room:

- Empty means online with a known count of 0 players. A server with players, or
  whose players nobody counts, is never stopped.
- The smallest set goes, the least memory first. They stop as with the Stop
  button: the game saves, and an after-stop backup follows when it is set up; it
  is not waited for. Once they are offline the new server starts. This is a swap.
- If that does not free enough, the start is refused, nothing is stopped, and the
  answer names the servers holding the memory with their players.
- A restart after a crash takes only free room.

While a swap runs, the server shows as waking and its page says "X goes to sleep
to make room for Y". The one that slept says "Fell asleep to make room for Y"
until it starts again. Stop calls the start off; the servers already stopping
still go down. If one of them is not offline within 5 minutes, nothing starts and
the page keeps the reason until the next start.

Those notes live in memory. A swap that a restart of the panel cuts short goes on
after it, see [lifecycle.md](lifecycle.md#jobs-that-survive-a-restart).

### Who may put a server to sleep

| Start by | May put to sleep |
|---|---|
| a member, the API or MCP | empty servers they have `server.power` on, or any empty one under the same limit with `open_swap` |
| a player's knock on a bridge | empty servers of the same owner: the owner set the bridge up |

Friends who share a box usually have access to all its servers, so it simply
works for them. Someone with access to one server only is told what is in the
way; servers they may not see are counted but never named. Owners,
admins and operators can stop a server that has players by hand. A start never does.

### Where it shows

| Place | What |
|---|---|
| Machines, a machine's page | a bar of who holds the memory, who has players and who can sleep |
| Servers | all connected machines as one pool: what is free in total, then the same bar for each |
| A server's page and card | what Start does to others, before it is pressed; the page names the machine it runs on now, or last ran on |

### Limits

A limit says "at most N of these servers at once", wherever they run. It is for
those who want fewer servers than would fit, and lives at `/machines/limits`,
behind a button on the Machines page. Limits were called libraries before; the
tables `libraries` and `library_servers` (keyed by the server, which keeps it
under one limit) stay, the old addresses redirect, and the machine a library
could name is gone, since memory now counts on every machine.

| Setting | Meaning |
|---|---|
| Name | up to 60 characters |
| Running at once (`max_running`) | 1 to 100; lowering it stops nothing by itself, the next start makes the room it needs |
| Members may put any empty server to sleep (`open_swap`) | off by default |
| Servers | any of the owner's servers that are under no other limit |

Creating, changing and deleting one needs `server.settings` on all servers of the
owner; `server.view` on one of its servers shows it, the others as a number.
Deleting a limit keeps its servers.

### Data placement

| Capacity | Where data lives between sessions | Switch time |
|---|---|---|
| Fixed machine (VPS, home PC, NAS) | on the machine's disk, plus snapshots in storage | seconds |
| Fixed machine, disk full | least recently played servers are evicted to storage only | restore time |
| Cloud, cold | storage only | VM creation + restore |
| Cloud, warm | the stopped VM's disk | VM start |

Eviction to storage is planned. It will never remove the last snapshot. A server is evicted only after its
latest snapshot is verified.

## Server settings

| Setting | Default | Meaning |
|---|---|---|
| `idle_after` | from the overlay, else 10 min | no players for this long → sleep |
| `max_session` | none | hard stop after this long, for budgets |
| `schedule` | none | cron windows when the server may run or must stop |
| `sleep_mode` | `cold` on cloud, `resident` on fixed machines | see [lifecycle.md](lifecycle.md) |
| `snapshot_every` | none | snapshots while online, off by default |
| `keep_snapshots` | 10 | newest snapshots kept by rustic `forget`; see [storage.md](storage.md#server-settings) |
