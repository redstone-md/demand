# Changelog

All notable changes follow [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
and [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- A website in English and Russian, in `site/`: a 3D story told by the scroll, guides and the list of games. It is
  published to GitHub Pages from `main` once Pages is on

### Changed

- The READMEs have new graphics and shorter texts

## [0.2.9] - 2026-12-31

Update the agents of machines that run games which leave for Steam through a bridge, and of bridges of a domain name
that leads by country; the rest work as they are.

### Added

- A server can have up to five bridges, such as one more in a country the first cannot be reached from. All of them lead
  to the same game and wake it
- A server can have up to ten domain names, each leading to a bridge of your choice
- A domain name can lead each player to the bridge of their country, such as Russia to one bridge and everyone else to
  another. The bridges answer DNS for it themselves, so open their port 53 for UDP and TCP
- Settings → Address opens further ports of a server for what needs its own, such as Plasmo Voice, Simple Voice Chat,
  Geyser or a web map. Bridges carry them too

### Changed

- The settings of a server are 7 sections of cards instead of 14, and hardly any of them scrolls. Address has all of the
  server's bridges, domain names and ports together; a bridge is changed in a dialog, with the rare settings folded away
- Your account's settings, a machine, storage, notifications and backups follow the same layout with fewer sections
- The list of signed-in devices names the browser and system
- Every list of choices opens in the panel's own style instead of the browser's

### Fixed

- A server's card no longer flickers with a bright line, or jumps at its lower edge, under the pointer
- The banner of a server no longer flashes in daylight and starts its animation over each time a server opens

## [0.2.8] - 2026-12-31

Only the panel needs the update.

### Added

- The new look of the Relic launcher (0.1.0 and newer):
  - a server shows its banner from the panel or one of five landscapes, each with a floating island of its own. Choose
    it on the Launcher tab
  - the launcher can have a logo and a wallpaper, and a post a picture
  - the preview shows all four looks players choose from: Panorama, Shelf, Island and Library
- The invite page offers the launcher's installer for the player's system and says what to press when Windows or macOS
  warns about it
- The list of servers has a search by name, game and owner, and filters by owner, state and game
- A server's bridge can stand on a machine of whoever sets it up, not only of the server's owner

### Fixed

- Players see a server's banner in the launcher when it is one of the panel's designs, not only an uploaded picture
- Installing a mod leaves the libraries it needs alone when the server has them already. They used to be updated too,
  and a newer one could refuse the server's loader, so the server did not start.
- An admin sees everyone's servers in the list. They could open them by link only
- Search and pages in the list of games and in the list of users work when opened inside the panel, not only after a reload

## [0.2.7] - 2026-12-31

Only the panel needs the update.

### Changed

- A new server gets its game's usual port, such as 28015 for Rust, instead of 25565 or the next free one. One that only
  runs in the cloud gets it even when other servers use that port
  ([servers.md](docs/domains/servers.md#ports)).

### Fixed

- After an update of the panel a machine could stay known by an address inside Docker until its agent reconnected, so
  its bridges and domains failed ([compute.md](docs/domains/compute.md)).
- The address of an Enshrouded server names the port players join. An existing server takes them on the port in its
  address from its next start.

## [0.2.6] - 2026-12-30

Update the panel, then the agents on the machine that is a Rust server's bridge and on the one that runs the server,
then restart the server. Other machines can wait.

### Added

- A Rust server can try the game's new engine: Game → Version and mods → "New engine, test, no plugins". Choosing
  anything else brings the usual version back ([rust-plugins.md](docs/domains/rust-plugins.md#new-engine)).

### Changed

- "Start in the cloud" says that a server placed only in the cloud gets a new machine even when your own have room.

### Fixed

- Players can join a Rust server through a bridge on another machine: it kicked them with "Steam Auth Failed"
  ([bridges.md](docs/domains/bridges.md#the-way-out-to-steam)).

## [0.2.5] - 2026-12-30

Only the panel needs the update.

### Changed

- "Create a machine when a player connects" is a section of its own in a server's settings, "Start in the cloud", and
  warns while any join counts ([bridges.md](docs/domains/bridges.md#create-a-machine-when-a-player-connects)).

### Fixed

- A server with a lasting address had no way to turn that setting on.
- An automatic server that moved to another own machine lost that setting.

## [0.2.4] - 2026-12-30

Update the panel, then the agent on the machines whose bridges are to wake servers only for some players.

### Added

- A sleeping server can start only for some players: those on the Minecraft whitelist, or a list of Minecraft names or,
  for Rust and Valheim, of SteamIDs. Scanners, server browsers and strangers leave it asleep
  ([bridges.md](docs/domains/bridges.md#who-may-wake-it)).
- Rust players who wake a server with such a list read in the game how long the start takes.

### Fixed

- The launcher's skin dialog went back to the old arms for a moment after a skin was put on.
- Many players without a skin no longer queue for Steve's while Mojang does not answer.

## [0.2.3] - 2026-12-30

Update the panel, then the agent on every machine: load figures need both.

### Added

- A running server's overview shows its CPU, memory, disk, disk I/O and network use live, with a chart of the last ten
  minutes, and the console shows the current figures beside the log
  ([servers.md](docs/domains/servers.md#load)). API clients read them with `read_usage`.
- Launcher players who chose no skin wear the one of the Minecraft account with their name, or Steve's when there is
  none ([launcher.md](docs/domains/launcher.md#skins-and-capes)).

### Removed

- The number of buffered lines in the console's side rail; the line count stays above the log.

## [0.2.2] - 2026-12-29

Update the panel, then the agent on machines with Podman, and stop and start the servers that run there: until then
they cannot be joined, except through an entrance on the same machine.

### Added

- Rust servers have a Plugins tab for Oxide and Carbon: the uMod catalog, installs with the plugins they require,
  updates, uploads of `.cs` files, and the reason when a plugin did not load
  ([rust-plugins.md](docs/domains/rust-plugins.md)).
- A Rust plugin's settings open as a form with search, or as text, and its permissions as switches for everyone and
  for admins. Changes reach the running server without a restart.
- A server can run only in the cloud: choose it as its machine, and it never uses your own machines
  ([servers.md](docs/domains/servers.md#automatic-placement)).
- AWS machines with 16 and 32 GB: `r7i.large`, `m7i-flex.xlarge` and `r7i.xlarge`.

### Changed

- What a server does between games is chosen with two cards under Sleep: keep the disk, which starts fast and shows
  the disk's price, or start from the backup, with no cloud machine or disk billed between games. The price estimate
  follows the choice.
- With the second one the Stop button also backs the server up and deletes the cloud machine made for it alone; before,
  only the idle stop did, and the disk stayed billed.
- Settings saved by an API client without `idleAfter` or `idlePolicy` keep them.
- The agent passes on console lines of up to 16,000 characters instead of 1,000. Its server log keeps 1 MiB at most.

### Fixed

- A Rust server changed from Oxide to Carbon starts: the game's own files, which Oxide replaces, are restored first.
- Servers on machines with Podman can be joined, also through a bridge. On Ubuntu 24.04, which new cloud machines run,
  Podman accepted connections to the game's ports and passed none on.
- An automatic start on an AWS account with the free plan passes over the machine types the plan refuses and takes
  the cheapest it allows, such as `m7i-flex.large` in place of `t3.large`.
- A file saved in the panel replaces the old one as a whole: a full disk or a lost connection no longer leaves it empty.
- A cloud machine is not deleted when its server backs up to a folder on that machine, when the last backup began
  while the server still ran, or when its files changed after the backup. A release first waits for running
  downloads, and until it ends the panel changes neither the files nor the backup storage.

## [0.2.1] - 2026-12-28

Only the panel needs the update: agents from 0.1.0 on take the larger uploads.

### Added

- ChatGPT, Claude and other AI apps connect with OAuth: enter `https://<domain>/mcp` in the app, sign in to the
  panel and choose View only or Full control. Settings → AI apps lists the connected apps and disconnects them
  ([api.md](docs/api.md#connected-apps)).
- Mods, plugins and files of up to 100 MiB upload in the browser, up from 8 MiB, with their progress. A replaced
  file stays in place until the new one has arrived.
- MCP tools that change nothing say so, and clients need not ask before they call them.

### Fixed

- An invite looked invalid after signing in to an existing account from its page, until the page was reloaded.

## [0.2.0] - 2026-12-27

Update the panel before the agents: an older panel starts no game servers on a machine that runs Podman.

### Added

- 11 games and programs, 267 in all: Hytale, Conan Exiles Legacy, Sunkenland, Contagion, Soldat 2, Just Cause 3
  Multiplayer, Kerbal Space Program with Luna Multiplayer, Sonic Robo Blast 2, SCP: Secret Laboratory with EXILED,
  and Canvas and LeviLamina for Minecraft.
- Minecraft Bedrock, Factorio, TeamSpeak 3 and TeamSpeak 6 run on ARM machines, and move between ARM and x86 ones.
  An egg says that its game does with a `box64` image ([games.md](docs/domains/games.md#arm-machines)).
- Web addresses in the console are links.
- Game servers run on Podman as well as on Docker. New cloud machines get Podman, which needs no daemon, and
  `agent.sh --install-engine` installs it on a machine that has neither; `--install-podman` moves a machine from Docker to it
  ([compute.md](docs/domains/compute.md#container-runtimes)). Machines with Docker go on as before.
  Podman takes some 40 MiB less, which matters on a machine with 1 GB.

### Fixed

- New Minecraft Bedrock servers let nobody in: the newest server turns its allow list on. There is a switch for it
  now, off by default. On a server that is closed this way, save its Game tab once.
- A line sent to the console could be lost when many followed each other.
- The badges on a machine's card stood out of line.

## [0.1.0] - 2026-12-26

The first release. Demand runs game and voice servers only while people play: a server sleeps when
the last player leaves and starts when a friend connects. Sleep works in the games whose players
Demand can count; [games.md](docs/domains/games.md#how-sure-each-count-is) lists them.

- 256 games and voice servers built in, and any other Pterodactyl or Pelican egg can be imported.
- Servers run on your own machines, at home behind NAT too, or on AWS and Google Cloud with your
  own credits. They move between machines with their files, and friends keep one address.
- Encrypted backups in your own storage, checked by trial restores and readable without Demand.
- Modpacks, mods, saves, console, files, team access, notifications, an API and an MCP server.
- One command installs it; a wizard in the browser does the rest, in English or Russian. See
  [deployment.md](docs/deployment.md).

Not tried on a real account yet: spot machines on AWS, and everything on Google Cloud.

The changes below are those since 0.1.0-rc.5.

### Added

- Every setting of the built-in games is explained in English and Russian and has a control that
  fits: switches, lists with named values, sliders, hidden passwords. They are sorted into
  sections such as World, Rules and Version. See
  [games.md](docs/domains/games.md#what-the-settings-mean).
- 80 more games in the catalogue, 256 in all: Conan Exiles Enhanced, SCUM, ICARUS, Craftopia, VEIN, Counter-Strike 1.6
  and Half-Life mods, Natural Selection 2, Desynced, The Riftbreaker, Sapiens, Wreckfest, OpenArena, Teeworlds,
  Warzone 2100, Freeciv, Unciv, SuperTuxKart, Jamulus and others; for Minecraft also Folia, Mohist, Arclight, Youer,
  Sponge, PocketMine, PowerNukkitX, Endstone, WaterdogPE and NanoLimbo. Strategy games have a shelf of their own. See
  [games.md](docs/domains/games.md#built-in-eggs).
- Players are counted, without bots, on OpenArena, Urban Terror, World of Padman, Unvanquished, ET: Legacy and Xonotic,
  so these servers can sleep. Needs agents of this version.
- A new server starts with the memory its game needs and with an administrator password of its
  own instead of the well-known one of its egg.
- TeamSpeak 3 servers have a Voice tab instead of Players, Mods and Saves: channels with the
  people in them, moving, messages, kicks and bans, groups, keys, pictures and icons of
  channels, and a ready set of channels. The overview names the people. Needs agents of this
  version. See [voice.md](docs/domains/voice.md).
- A new TeamSpeak 3 server gets an administrator password when none is typed, so its people
  are counted from the start.
- TeamSpeak servers on a domain get an SRV record, so people join without typing the port.
- A mod that breaks the start of a Forge, NeoForge or Fabric server is switched off and the server
  starts without it, unless another mod or the world needs it. The console names it, and the Mods
  tab turns it on again. Needs agents of this version. See
  [modpacks.md](docs/domains/modpacks.md#mods-that-break-the-start).
- Players' launcher: Demand hosts the [Relic](https://github.com/redstone-md/relic) launcher.
  A player presses Play and is on the server; the game, the loader, Java and the server's
  mods, client-only ones included, install themselves. Works with packs from Modrinth and
  CurseForge, FTB servers and mods you added. Players have accounts of their own, made with
  an invite code, and nobody can join under someone else's name. Turn it on per server in the
  Launcher tab. Needs agents of this version. See [launcher.md](docs/domains/launcher.md).
- Skins and capes in the players' launcher, visible to everyone on the server. Players choose
  the skin themselves, capes come from you.
- The launcher's own look: title, colours, links and news, with a preview, at
  `/servers/launcher`.
- An invite to the launcher is one link: its page has the download, the address and the code.
- A server from your own `.mrpack`: upload the file on the modpacks page. A newer file on the
  server's page updates the pack. Needs agents of this version. See
  [modpacks.md](docs/domains/modpacks.md#your-own-mrpack).
- CurseForge modpacks and maps work without a key of your own in official images. Your own key
  still replaces the built-in one. See
  [modpacks.md](docs/domains/modpacks.md#the-curseforge-key).
- Packs of Feed The Beast and Technic in the modpack catalogue, beside Modrinth and CurseForge,
  without a key. Needs agents of this version. See
  [modpacks.md](docs/domains/modpacks.md#sources).
- Any Minecraft: Java Edition server can get another modpack, or its first one, from its Mods
  tab. The old world stays among the saves and the old mods move to a folder of their own. See
  [modpacks.md](docs/domains/modpacks.md#another-pack).
- Your own packs: uploaded `.mrpack` files are kept under Mine in the modpacks, and a server with
  mods can be saved as a pack with its mods, configs and scripts. Make other servers from it or
  download the `.mrpack`. Needs agents of this version. See
  [modpacks.md](docs/domains/modpacks.md#your-own-packs).
- Launcher: choose which mods players switch on themselves, with their names, icons and
  dependencies, and whether players may add resource packs and shaders of their own. See
  [launcher.md](docs/domains/launcher.md#what-players-choose).
- Limbo: a player who joins a sleeping Minecraft server is no longer sent away.
  They wait on a small island with the progress of the start and get to the server
  by themselves (1.20.5 and later). With Forge, NeoForge and older clients they wait
  on the login screen instead. Needs agents of this version. See
  [bridges.md](docs/domains/bridges.md#limbo).
- Players are counted in ten more games, so their empty servers go to sleep too: Palworld,
  Satisfactory, ARK: Survival Ascended, Factorio, Terraria, tModLoader, TShock, Don't Starve
  Together, TeamSpeak 3 and Mumble. When a game needs a setting for it, such as Palworld's
  REST API on servers created before this version, the Players tab says which. Needs agents
  of this version. See [games.md](docs/domains/games.md#how-sure-each-count-is).
- Restart: one button stops the server and starts it again by itself, whether the
  page stays open or not.
- Minecraft players are kept through a restart, a planned move and, without
  Mojang's check, a crash: they wait on the island and come back on their own
  (1.20.5 and later, behind a bridge). See
  [bridges.md](docs/domains/bridges.md#restarts-crashes-and-moves).
- Waiting room: choose one of four islands and write your own title and line, under
  Settings → Waiting room. Needs agents of this version.
- Players of modded servers see the progress of the start in a window (1.21.6 and
  later) instead of a silent login screen.
- Notifications in Telegram and Discord: when a server crashes and when Demand
  stops restarting it, a backup fails, a cloud machine cannot be created or
  started, your own machine goes offline with a server on it and comes back, a
  disk is nearly full, or cloud credits run out. Messages about players waking a
  server are off by default. Connect a channel on the new Notifications page: a
  bot of your own, whose chat Demand finds by itself, or a Discord webhook. Each
  channel has its language and its choice of events. See
  [notifications.md](docs/domains/notifications.md).
- Demand checks that backups restore: about once a week, while a server sleeps on a
  machine that is on, its newest backup is restored into a temporary folder and
  every file compared. The Backups tab shows the result and has a Check now button.
  Starting the server ends a check at once. Needs agents of this version. See
  [storage.md](docs/domains/storage.md#checks).
- Demand has a licence: [AGPL-3.0](LICENSE), with the exceptions in [NOTICE.md](NOTICE.md).

### Changed

- The built-in eggs that install a modpack by its id are no longer offered for new servers; the
  catalogue does it. Servers that run one keep it.
- A restart or an update of the panel no longer drops what it was doing: restarts,
  wakes, starts that wait for room, backups after a stop and releases of idle
  machines go on by themselves. See
  [lifecycle.md](docs/domains/lifecycle.md#jobs-that-survive-a-restart).
- Agents find the panel again within 20 seconds of its return instead of a minute.
- The first backup after a failed check removes damaged files from the storage and
  stores again what is missing.

### Fixed

- Mod names are readable instead of one letter wide. On phones the header of the launcher's
  players no longer squeezes its text into a column, and a machine keeps its name beside its badges.
- A running server's card could lose its picture and name in Safari on an iPhone.
- The overview asks to confirm the email address only when the panel can send email.
- Installers of older games: all 176 were checked and 167 corrected, among them ones that no longer installed or
  started (Minetest, Longvinter, Puck, Clone Hero, Valheim Plus, V Rising with BepInEx, Stationeers with BepInEx) and
  settings that never reached the game. [CHANGES.md](crates/control/eggs/CHANGES.md) lists them. Existing Longvinter and
  Nazi Zombies Portable servers need a reinstall.
- A failed Steam download no longer counts as an installed game: it is tried again, then reported.
- Saves of Valheim 1.0 can be imported.
- Modpacks: mods a server needs, such as Supplementaries, were left out as if they ran only in the
  player's game. An `.mrpack` that marks files as unsupported on one side is now followed.
  Needs agents of this version.
- A server whose address is at the entrance beside the panel can get a domain: Demand looks up the
  IP of the entrance's name instead of refusing it.
- Packs for Minecraft 1.7.10 and 1.8.9 with an early Forge build asked for a build that does
  not exist.
- Creating a server from a modpack on its page failed with "missing field `market`".
- Starting a server that was still stopping cut off the save of its world, and Demand then took
  the running server for a stopped one. The start now waits for the stop.
- Game settings kept in JSON, INI, YAML and XML files reach the game: about 40 games,
  among them Factorio, Don't Starve Together, Satisfactory, Enshrouded and Space
  Engineers, ignored the name, password, player limit or port set in the panel. Needs
  agents of this version.
- Valheim starts: it crashed because the user it runs as had no name in its container.
  Game containers now begin with an empty `/tmp` in memory, up to 512 MiB.
- Restoring from a damaged repository ends with a readable reason instead of a crash
  of the worker.
- A backup no longer fails when only the cleanup of older snapshots does.
- The command that adds a machine installs the agent of the panel's own release. With
  only pre-releases published it ended with a 404.

## [0.1.0-rc.5] - 2026-12-22

### Added

- Servers move between machines with their files, with no backup storage: they are
  copied directly, checked, and only changes are sent the next time. The overview
  and the Minecraft list show how far it is. Needs agents of this version. See
  [moves.md](docs/domains/moves.md).
- A spare copy on another machine, after each stop and every 15 minutes of play.
  When a machine is off, its servers go on from there; Demand asks first if the
  copy is older, and keeps the newer files of a machine that comes back.
- One address that never changes: the entrance, a machine that is always on, passes
  players on to wherever their server runs, with every port of the game. New
  servers use it; existing ones get the offer under Settings → Address.
- Machines make room by themselves. Every start checks the memory of the machine it
  goes to; when it does not fit, an empty server goes to sleep for it, and one with
  players never does. The machine, server and server list pages show who holds the
  memory, and Start says beforehand whom it puts to sleep. See
  [servers.md](docs/domains/servers.md#room).
- Minecraft players are shown with the head of their skin, which turns to the
  pointer. The panel fetches skins from Mojang itself; `PLAYER_HEADS=off` stops it.
  See [servers.md](docs/domains/servers.md#players).
- The server icon can be cut from any picture on the Properties page, and ready
  styles (With friends, Public, Hardcore, Creative) fill in several settings.
- Saves: a server keeps several worlds and changes between them in seconds, also
  while it runs, with one restart. New worlds with a seed, copies, and imports of a
  ZIP from any game Demand knows; for other games the owner chooses the folders.
  Needs an agent of this version. See [saves.md](docs/domains/saves.md).
- A catalogue of Minecraft maps from CurseForge that installs a map as a new save.
  See [saves.md](docs/domains/saves.md#maps).
- A setup wizard greets the owner of a new instance: how Demand works as a short
  animated story, then the account, machines, backups, a domain and the first
  server. It continues after a reload or on another device. A checklist on the
  overview keeps what is left, and Settings replays the story. Invited members get
  one page of welcome. See [setup.md](docs/domains/setup.md).
- `panel.sh` needs no arguments: it asks in English or Russian, works without a
  domain, checks ports, memory, disk and DNS first, offers to install Docker, adds
  the machine to the panel by itself and ends with the link of the wizard. See
  [deployment.md](docs/deployment.md#install-the-panel).
- `demand-setup link` in the control container prints the link of the first visit,
  and the image has a health check.
- The catalogue grew from 25 to 175 built-in eggs: ARK, DayZ, Arma, Squad, Left 4
  Dead 2, Team Fortress 2, FiveM, Assetto Corsa, Euro Truck Simulator 2, Core Keeper,
  Vintage Story, OpenTTD and many more, with covers, icons and two new shelves
  (Adventure, Racing and sport). Minecraft gained Quilt, Spigot, crossplay, Tekkit
  and other Technic packs, CurseForge, Modrinth and FTB installers. Valheim, V
  Rising, Stationeers, Space Engineers and Assetto Corsa show their variants under
  one game. See [games.md](docs/domains/games.md#built-in-eggs).
- Eggs of old Pterodactyl panels (`PTDL_v1`) can be imported.
- DayZ, Squad, Arma 3, Killing Floor 2, Insurgency: Sandstorm and GoldSrc games
  report their players, so they can sleep when empty.
- Games get every port they need, not only the first: Steam's query port, Rust+,
  Satisfactory's reliable port and others are published and checked for conflicts.
  A new server gets free ones by itself; administration ports such as RCON stay
  closed. Needs an agent of this version. See
  [servers.md](docs/domains/servers.md#ports).
- NeoForge is a built-in egg.
- An admin can connect CurseForge with a key of their own, in the panel or through
  `CURSEFORGE_API_KEY`. See
  [modpacks.md](docs/domains/modpacks.md#the-curseforge-key).
- Modpacks: a catalogue of Modrinth and CurseForge packs in the new server flow. Pick a
  pack and a name; the loader, game version, Java and memory come from it. A server shows
  its pack, tells when a newer version is out and changes it, keeping worlds and edited
  files. Needs an agent of this version. See [modpacks.md](docs/domains/modpacks.md).
- Touch gestures: swipe between a server's tabs, settings sections and the steps of
  a form, pull down to reload in the installed app, pull a dialog down to close it.
- A turning wall of game covers on the landing and sign-in pages, and a server banner
  that shows night, energy, daylight or embers with the state of the server. Both
  stand still when the system asks for less motion.
- A bar with the main places at the lower edge on phones.
- Personal API tokens for scripts and AI agents (Settings → API tokens). A
  request with `Authorization: Bearer dmd_pat_...` acts as the token's owner;
  managing tokens, the password, devices and the account still needs a browser
  session. See [identity.md](docs/domains/identity.md#api-tokens).
- An MCP endpoint at `/mcp` for AI agents: every panel action is a tool, and
  `list_pages` and `read_page` return the data of any page, with the rights of
  the account whose token or session signs the request. `docs/api.md` covers
  it, the HTTP API behind it and client setup.
- Spot machines on AWS, for cloud machines and for automatic placement. Forms and
  quotes show the current spot price beside the on-demand one, and the meter
  counts it. When AWS takes the machine back, the agent sees the notice, the
  servers are stopped and backed up, and the pages say so. On-demand stays the
  default. Not yet tried on real AWS. See
  [compute.md](docs/domains/compute.md#spot-machines).
- Google Cloud accounts, connected by a service account key: Demand creates,
  sleeps, wakes and deletes Compute Engine machines, on demand or spot, by hand
  or for automatic placement. Prices come from a dated table and are estimates.
  Not yet tried on the real Google Cloud. See
  [compute.md](docs/domains/compute.md#google-compute-engine).
- The overview of a server that crashed says why in plain words (out of memory,
  port in use, EULA, wrong Java version, mod or plugin, missing file, full disk)
  with the console lines before the crash. The last 5 crashes are kept, failed
  installs too. Needs an updated agent. See
  [servers.md](docs/domains/servers.md#crashes).
- A server can restart itself after a crash: a setting, off by default, at most
  3 times in 10 minutes, and in a library only into a free place. See
  [lifecycle.md](docs/domains/lifecycle.md#restart-after-a-crash).
- A server with "backup after each stop" is backed up after a crash too. Such
  snapshots are marked and counted apart, so they never push out a good one.
- Deleting a server can delete its backups too, in any storage. One of the
  owner's online machines does it, and the server stays until they are gone. See
  [storage.md](docs/domains/storage.md#deleting-backups-with-a-server).
- A backup that would not fit is refused before it writes anything, with the
  sizes. Storage and the Backups tab warn when a storage is over 90 % full. See
  [storage.md](docs/domains/storage.md#space).
- Libraries: a group of servers of which only a set number runs at a time.
  Starting a server in a full library stops an empty one first, then starts;
  with players on every running server the start is refused and names them. It
  applies to the Start button, the API and players waking a server through a
  bridge. See [servers.md](docs/domains/servers.md#limits).
- A Players tab on every server: who plays now, with names where the game gives
  them, and why there is no count when there is none. Minecraft Java servers
  also show the whitelist, operators and bans there; on a running server players
  can be added, removed, kicked and banned, on a stopped one removed. See
  [servers.md](docs/domains/servers.md#players).
- Players are counted on Minecraft Bedrock and on Steam games that answer A2S:
  Rust, Valheim without crossplay, Counter-Strike 2, Garry's Mod and other
  Source games, 7 Days to Die, V Rising, Enshrouded, Unturned, Project Zomboid
  and ARK: Survival Evolved. It needs the new agent and a restart of the server.

- The panel installs as an app on phones and computers (Settings → App, or the
  sidebar), with its own icon and window and a page for when there is no
  connection. It needs HTTPS. See [frontend.md](docs/frontend.md#installable-app).
- Games have icons, covers and banners. The panel fetches them from Steam for 35
  known games, keeps them on disk and serves them itself; `GAME_ART=off` turns it
  off. See [games.md](docs/domains/games.md#artwork).
- A server's banner and icon can be changed to a design or an uploaded PNG, JPEG
  or WebP, and an admin can do the same for an imported or copied egg.

- "Start when a player joins", one switch for a Minecraft Java server on your own
  machine (Settings → Sleep and the overview): the machine answers players on a
  free port, 25565 first, and starts the server when one joins. On by default for
  new servers; existing ones stay as they are. See
  [bridges.md](docs/domains/bridges.md#start-when-a-player-joins).
- While a server behind a bridge sleeps, starts or saves its world, the
  multiplayer list shows its own icon, MOTD, version and player limit, and below
  them its state with a progress bar timed by its last start. Joining tells the
  same. In English or Russian, set in the Bridge form.
- The console and the server's overview say when a player's join started the server.

### Changed

- Libraries are now optional limits, "at most N of these at once", behind a button on
  the Machines page. Existing ones keep their name, servers and number; the machine a
  library could name is dropped, since memory counts on every machine. The actions and
  MCP tools are `create_limit`, `update_limit` and `delete_limit`.
- A machine that ran more servers than its memory holds is not overfilled any more: the
  next start there puts an empty server to sleep or is refused.
- A cloud machine is created for an automatic server only when putting empty servers to
  sleep on your own machines does not make room.
- The Properties page is new: the message is typed in its colours in the server
  list entry, difficulty, mode and terrain are chosen by picture, the distances show
  on a chunk map, and a search finds any setting.
- The Players tab shows those who play as cards; one field finds a player in a list
  or adds them.
- The first account needs the one-time setup code from the installer's link or the
  log, so nobody can claim a fresh instance. Instances with an account do not
  change.
- Cookies are marked secure only when `APP_URL` is https, so signing in works on a
  panel opened by its address in the local network.
- On phones and tablets every dialog, confirmation and the menu is a drawer that
  follows the finger and closes with a pull down; with a mouse they stay windows.
  The phone's menu shows all its sections without scrolling.
- Minecraft is one game in the library. Paper, Purpur, Fabric, Forge, NeoForge,
  Vanilla, Bedrock and Velocity are picked inside it, as are Terraria and tModLoader.
  See [games.md](docs/domains/games.md#games-with-several-server-programs).

- The tabs of a server share one header that stays the same, and keep what was
  opened, filtered or typed in them. Leaving a server with unsaved changes asks first.
- The admin area uses the same menu as the rest of the panel.
- Loading shows as moving blocks, in buttons, panels and between pages.
- The panel no longer needs scrolling to reach a setting; only tables, catalogues
  and logs scroll. A server, a library and a game open in one window, and the
  settings of a server, a machine, a library and the account are a list of
  sections with one open.
- A new server or library is set up step by step, with a preview of the server
  beside it.
- Servers find their machine by themselves: a new one is placed automatically
  unless you pick a machine. It remembers where it last ran and starts there
  again; when servers running there leave no room, or that machine is offline, it
  moves with its backup to another own machine, else to a cloud. A start that
  would lose changes newer than the last backup is refused and says which machine
  to connect. See [lifecycle.md](docs/domains/lifecycle.md#where-a-server-starts).
- **Your machines are now offered to automatic placement by default**, the ones
  already enrolled included; turn it off on a machine's page. Servers on a chosen
  machine stay pinned to it until you switch them to *Pick automatically*.
- A new server is offered a port that none of your servers uses.
- An automatic server on your own machine sleeps there when nobody plays instead
  of being removed after a backup; *Release* can still be chosen.
- The server's overview shows its address, the end of the console, players and
  facts on one screen. The game library has covers, genres and search.
- Pages, tabs, steps and numbers are animated; with *reduce motion* set in the
  system nothing moves.
- Sleep on idle now works for those games too, and their settings show it.
  **Existing servers of these games had the default of 10 minutes stored without
  effect**: after the agent is updated and the server restarted, an empty one
  stops. Set *Sleep after* to 0 to keep it running.
- The overview shows the real state of the account: running servers, players,
  machines online, 30-day cloud spend, the server list and which servers have no
  backups. A new account sees its set-up steps instead.
- Every page shares one grid: the same edges, gaps and card style. Blocks size
  themselves by the space beside the sidebar, not by the window.
- Storage lists targets across the full width with the add forms below; on
  Clouds the credits of an account open on click. Form fields have a visible border.
- A refused start, stop or kill says why beside the buttons.
- On phones the open server tab scrolls into view, the console bar and the user
  list fit the screen, and buttons with long labels wrap.

### Fixed

- The overview no longer says that nobody is playing when a game counts its players
  without naming them.
- Automatic placement skips machines without Docker, and ARM machines for games that
  need x86.
- A player listed twice after a change of the online mode is shown once, and
  removing them removes both entries.
- On a phone a page could be cut off half-way and refuse to scroll. Pages there now
  scroll as a whole.
- Panels keep a usable height on low windows; the page scrolls instead.
- Server settings can be saved again for games other than Minecraft Java; the
  form was refused with "missing field `idleAfter`".
- A refused start, stop or delete, such as a cloud with no free machine, is
  shown beside the button instead of replacing the page.
- A player who joined while the server was stopping, backed up or restored, or
  within a minute of its last start was told "Starting" and nothing happened.
  The join is now remembered and the server starts as soon as it can.
- The free space of a local storage on a network share (NFS, SMB) is the share's,
  not that of the disk it is mounted on.
- A library no longer gives away the place of a server that is still stopping when
  the database cannot be read for a moment.
- Backups of servers with a symbolic link in their folder, such as every NeoForge
  server, no longer fail their check.
- `demand-restore` on Windows keeps a restore whose symbolic links could not be
  created, and says so, instead of refusing it.
- Long names, hosts and labels no longer push pages wider than the window, on any
  page from 320 px up, in English and Russian.
- More server messages (offline machine, unreachable domain address, protected
  member, unreadable secret) are shown in the page's language.
- Team page: a new invite link no longer stretches the invite tile past the page edge.
- `panel.sh --with-agent` tells you to enrol the local agent through the
  panel's public name instead of `127.0.0.1`. Through the loopback the gateway
  saw the agent at Docker's bridge address and showed players `172.18.0.1` as
  the server's address. To fix an existing agent, set `gateway` in
  `/var/lib/demand-agent/agent.json` to `https://<domain>:8443` and restart it.
- Errors of files, plugins, players, properties and domains are shown in the
  page's language.
- The overview of a game without a version variable showed its port as the
  version.
- The console of a server that Demand places by itself asked for a machine to
  be chosen.

## [0.1.0-rc.4] - 2026-12-21

### Fixed

- A server's container gets memory headroom above the server's memory (15 %
  up to 2 GiB, 10 % up to 4 GiB, 5 % above), as in Pterodactyl Wings. Java
  eggs give the heap 95 % of the limit, so without it the kernel killed
  Minecraft as soon as a player loaded chunks. Automatic placement counts the
  headroom, so a 1.5 GiB server no longer gets a 2 GiB cloud machine type. After
  upgrading the agent, stop and start each running server to apply the new
  limit: the agent keeps running containers as they are.

## [0.1.0-rc.3] - 2026-12-20

### Added

- `panel.sh --version vX.Y.Z` runs a given release, such as a pre-release,
  which moves neither the `latest` image tag nor GitHub's latest release.

### Fixed

- Snapshots and restores on Google Drive, Dropbox and OneDrive no longer fail
  when they outlive the drive's access token: the control plane sends the
  agent a fresh token every 20 minutes while the job runs.
- Deleting a server asks for confirmation first.
- A server's address reads "Appears once the machine is up" while its cloud
  machine boots, instead of the machine's id or name.
- Upgrade agents together with the panel: agents older than 0.1.0-rc.3 do not
  take renewed drive tokens.

## [0.1.0-rc.2] - 2026-12-19

### Added

- Releases: a `v*` tag makes CI push multi-arch images (`linux/amd64`,
  `linux/arm64`) to `ghcr.io/redstone-md/demand` and `demand-agent` as
  `X.Y.Z`, `X.Y` and `latest`, and create a GitHub Release with static agent
  binaries, `SHA256SUMS` and the version's notes from this file.
- `deploy/install/agent.sh`: installs the agent from a release with a checksum
  check, enrols it and runs it as the `demand-agent` systemd service;
  `--install-docker`, `--uninstall`. Machines → Add machine shows it as a
  one-line command.
- `deploy/install/panel.sh` and `deploy/compose.caddy.yaml`: the panel behind
  Caddy with automatic HTTPS for `DEMAND_DOMAIN`, with generated secrets.
- Russian for the sign-in, sign-up, password reset, email confirmation,
  settings, admin and error pages, for the messages the server sends to forms,
  and for the confirmation, reset and invite emails. The sign-in pages get the
  language menu, and OAuth sign-in returns to the language it started in.
- Google Drive connects with no Google Cloud setup: without
  `GDRIVE_CLIENT_ID` the panel uses Demand's built-in desktop client. Connect
  opens Google in a new tab; after allowing access the browser lands on a
  `127.0.0.1` page that does not load, and the owner pastes its address into
  the Storage page to finish. Errors for an expired attempt, another account,
  another attempt, a refused consent and a wrong address are shown in English
  and Russian. Your own web client still redirects back automatically.
  `demand-restore` signs in to Google Drive with the same built-in client by
  default. A drive connection now stays open for 30 minutes instead of 10.
  See `docs/domains/storage.md`.

- Team access: owners invite people by email on the new Team page with a
  preset (Player, Operator, Admin, Co-owner, Owner) or custom permissions over
  servers, machines, clouds, storage, domains and members, for all servers or
  chosen ones. The single-use link works for 7 days, is emailed when
  `SMTP_URL` is set and is always shown to copy; pending invites can be
  renewed or revoked. The link opens a sign-up form with the address locked,
  or attaches the access to an existing account after sign-in; only the
  invited address can accept it. Members are
  listed with their access and last visit, and can be edited or removed with
  effect on their next request. Nobody can remove or change the account that
  invited them, or the first account. An Owner grant from an instance admin
  makes the member an instance admin too. Every loader and action checks the
  member's permission; shared resources are marked with their owner, and
  actions on someone else's server go to its console log with the member's
  name. See `docs/domains/identity.md`.
- Admin: a Registration setting, invite only or open.
- On demand: a per-server idle policy, `sleep` or `release`. `release`, the
  default for automatic servers with a backup target and refused without one,
  stops the idle server, backs it up, waits for the verified snapshot, then
  deletes the cloud machine with its disk and clears the assignment; a failed
  backup (quota, drive token, network) keeps the machine asleep and says why.
  A Start or a bridge knock on a server without a machine wakes it: an own
  machine or the cheapest affordable cloud machine, wait for the agent,
  restore the latest snapshot, start. One wake runs per server; stages are
  timed in the console and an On demand tile. A wake cut short by a restart is
  redone on the same machine before the server starts. Release applies only
  to automatic servers and deletes a cloud machine only when no other server
  uses it; every start is refused while a release runs. See
  `docs/domains/lifecycle.md`.
- Bridges: **Create a machine when a player connects**, off by default, lets
  a knock run that wake; Minecraft players see "Starting — rejoin in about N
  min" (`BridgeSpec.starting_minutes`, field 9), other games are dropped until
  it is nearly up.
- Machines: own machines can be offered to automatic placement. They are
  used before any cloud, at price 0, least loaded first, with free memory
  measured from the heartbeat; the quote shows "Your machine X, free". Own
  machines are never deleted.
- Minecraft EULA consent on the server forms, with a link to the EULA; once
  accepted, `eula=true` is written to `eula.txt` before each start, and a
  start without it is refused.
- New columns `servers.idle_policy`, `servers.restore_pending`,
  `servers.eula_accepted`,
  `machines.auto_placement` and `server_bridges.create_machine`, each in a new
  migration.
- Domains, optional: connect a Cloudflare zone with a Zone:DNS:Edit token
  (sealed with the master key) and give servers a name in it. Demand keeps
  an A or AAAA record with a 60 s TTL and no proxying, plus
  `_minecraft._tcp` SRV records for Minecraft Java, pointed at the server's
  public address. A reconciler applies only the difference after a save,
  every 15 s for servers whose address moved and every 5 min for all.
  Demand changes only records commented `managed by Demand <server id>` and
  refuses names held by other records. A renamed server keeps its old
  records until the new ones are applied, a zone's token can be replaced
  with one for the same zone, and changes run under a lock per server. See
  `docs/domains/domains.md`.
- Bridges: an optional Bridge section in a server's settings makes one of the
  owner's online machines listen on a public port for that server and relay
  TCP, UDP or both to it. The game machine's agent dials out and keeps 1 to 4
  long-lived links (2 by default) to each bridge over mutual TLS with the
  gateway's PKI, so it works behind NAT; every player connection and UDP flow
  is a yamux stream on the least-loaded link, with a routing header naming the
  server. Links ping every 15 seconds, reconnect with jittered backoff and
  drain when the bridge set changes. A bridge on the game's own machine uses
  loopback. The bridge sends a PROXY protocol v2 header with each player's
  address; a per-server PROXY protocol setting, off by default, passes it on
  to the game (Paper, Velocity, BungeeCord) or strips it. The machine badge
  shows links, streams and bytes from the bridge's heartbeat. While the
  server sleeps, the bridge answers Minecraft Java's Server List Ping with
  "Sleeping — join to start", turns a join away with "Starting, rejoin in ~1
  min" and asks control to start the server; other games start on the first
  connection or packet. Control starts it only for its own bridge, at most once
  a minute. Machines show how many servers they bridge. New protocol messages:
  `BridgeSet` (`ControlMessage` 8), `TunnelSet` (`ControlMessage` 9),
  `WakeRequest` (`AgentMessage` 8) and `BridgeTraffic` (`Heartbeat` 6); new
  setting `BRIDGE_TUNNEL_PORT`
  (default 8444). See `docs/domains/bridges.md`.

- Cloud drives for backups: Google Drive, Dropbox, OneDrive and Yandex Disk
  connect from the Storage page with OAuth 2.0 and PKCE. Refresh tokens are
  sealed with the master key; agents get a short-lived access token per job.
  Each drive needs the operator's app in `<DRIVE>_CLIENT_ID` and
  `<DRIVE>_CLIENT_SECRET`; without them it is shown disabled.
- Demand storage: with `DEMAND_STORAGE_BUCKET`, its keys and
  `DEMAND_STORAGE_ROLE_ARN` set, every account gets a built-in target under
  `<bucket>/<account id>/` with a quota (`DEMAND_STORAGE_QUOTA_GB`, default
  5). Agents never get the bucket's keys: control assumes the role through
  STS with a session policy for the account's folder and sends one-hour
  keys with a session token (`S3Location.session_token`). Backups are
  refused once the quota is full, counting backups still running, with a
  hint to connect the user's own cloud. A deleted or moved server stops
  counting.
- Storage space: each target on the Storage page shows used and free space
  from the drive's API, the local disk or the Demand storage quota, and what
  Demand's repositories take; a backup that is known not to fit is refused.
  Local disks are read per machine, and a reading older than ten minutes no
  longer refuses a backup. `SnapshotList.repository_bytes` is optional, so
  an older agent's missing size is not taken for an empty repository.
- `demand-restore`: a standalone tool that restores a server's backups from
  its recovery kit when the Demand instance or its host is gone. It lists
  snapshots, restores the chosen one (the latest by default) into an empty
  folder with progress and checks the restored file count and bytes against
  the snapshot. Storage credentials are asked at run time and kept in memory:
  S3 and Demand storage keys, a local folder, or a browser sign-in to a
  drive with PKCE through a loopback redirect. Runs unattended with `--kit`,
  `--server`, `--snapshot`, `--out` and a `list` command.
- Recovery kit: a JSON download per target and per server with the
  repository locations and passwords, and no storage credentials, for
  restoring without Demand.
- Backups: a Storage page to add S3-compatible or local-disk targets, test
  them and remove them, with secrets sealed by the master key; a Backups tab
  on each server to pick a target, the number of snapshots to keep (default
  10) and whether to snapshot after each stop, to back up now, list
  snapshots, restore one after a confirmation and show the repository
  password. The agent takes restic-compatible snapshots with `rustic_core`
  in a low-priority child process, verifies each one by reading its tree and
  hashing the new packs, applies retention with `forget` and `prune`, and
  restores into a fresh directory that replaces the data only on success.
  Jobs run one at a time per server and stream progress; the machine stays
  awake while one runs and the server cannot start.
- Sleep on idle: a server online with no players for its **Sleep after**
  minutes (default 10, 0 never) stops by itself through the Stop path, so its
  cloud machine sleeps too; the console records the stop by Demand and the
  reason. The agent counts players of Minecraft Java servers with the Server
  List Ping every 30 s and reports them as `PlayerCount`; games without a
  player query never stop for being empty. The Overview and the console rail
  show "3 / 20 online" and "Sleeps in 7 min".
- Console upgrades: lines split into time, level and message with coloured
  level pills; ANSI and Minecraft § colours (hex included); a filter with
  level chips; download of the buffer as `<server>-console.log`; up to 5000
  lines kept in the browser in a virtualised list that stays at the end and
  counts new lines after scrolling up; command history per server in local
  storage, browsed with the arrow keys; suggestions from history, online
  players and common commands; commands, power actions and phase changes
  written into the console with who and when; a side rail with the address,
  version, players, status, uptime, the age of the last report and the
  buffer meter.
- Properties tab for Minecraft Java servers: `server.properties` as typed
  fields in Information, Gameplay, World, Network and Other sub-tabs, with
  ranges, hints and warnings, a live MOTD preview with `§` codes, a table of
  every other key, and a diff before saving. Saving rewrites only the changed
  lines, keeps comments, order and line endings, refuses when the file changed
  on the machine since it was read, and offers a restart while the game runs.
- Self-hosted packaging in `deploy/`: Dockerfiles for the control plane
  (non-root, data in `/data`, SQLite and PostgreSQL) and the agent (static,
  enrols from `DEMAND_GATEWAY` and `DEMAND_JOIN_TOKEN`), a Compose file with
  an `agent` profile, a PostgreSQL override and `.env.example`, and Unraid
  templates for both. Images are not published yet.
- Plugins and mods: a Plugins tab (Mods on Fabric, Quilt, Forge and NeoForge)
  on each server. It lists the jars in `plugins/` or `mods/`, identifies them
  on Modrinth by SHA-1 and flags updates; searches Modrinth's catalog for
  projects the server's software and game version can load; installs a chosen
  or default version with its required dependencies as a background job;
  enables and disables jars by renaming them to `.jar.disabled`, removes them
  and uploads your own. The agent downloads files only from Modrinth's CDN,
  with a size cap, and keeps them only when the SHA-512 matches.
- File manager: a Files tab on each server to browse its data directory,
  edit text files up to 1 MiB, upload files up to 8 MiB, create folders,
  rename and delete. Each operation is a request to the agent, which keeps
  every path inside the server's directory, symbolic links included, and gives
  new files to the game's user.
- Server console: a Console tab with the server's last 500 lines, updated
  every second, and a command field while the server runs. The agent streams
  the output without terminal colours and sends its kept lines again after a
  reconnect.
- Automatic placement: a server can be placed on the *cheapest cloud*.
  Its first start creates the cheapest machine type with room for it across
  the owner's cloud accounts, and deleting the server deletes the machine. The
  server forms show that machine, its price while playing and asleep, a
  monthly estimate, and how many hours of play the credits last.
- Cloud spending: estimated prices per machine type and region, a meter of
  the hours each machine and disk is billed, credits per account, and on the
  Clouds page the spend of the last 7 and 30 days, the current rate and how
  many days the credits last.
- Clouds: connect an AWS account with an access key, whose secret is sealed
  with the master key, and create machines in it from the console. A cloud
  machine installs Docker and the agent on first boot and enrols itself; it
  sleeps when its last server stops and wakes when a server starts, which the
  server shows as *Waking machine*. The Clouds page lists accounts and cloud
  machines with Wake, Sleep and Delete.
- `demand-providers` crate: the `ComputeProvider` trait and the EC2 adapter.
- Starting servers: a server is placed on one of its owner's machines with a
  port, and Start, Stop and Kill run it there. The agent installs the game
  with the egg's script, patches `properties` and plain config files, runs the
  egg's image in Docker with the server's memory and port, and reports
  Installing, Starting, Online, Stopping, Stopped or Failed, which the console
  shows live.
- Machines: add a machine from the console, which shows a one-time
  `demand-agent join` command; machines are listed with their OS logo, and a
  machine's page shows CPU, memory, disk and uptime, charts of the last hour
  to 30 days, the programs that keep it busy, its system and agent details,
  and removing it revokes its certificate.
- `demand-agent`: enrols with a token that pins the gateway's CA, then keeps a
  mutual-TLS gRPC session with heartbeats and reconnects with backoff
  (3.3 MB binary, about 5 MB RSS).
- Agent gateway in the control plane on `GATEWAY_PORT` (8443), with its own
  certificate authority; `GATEWAY_URL` sets the address in join commands.
- `demand-protocol` crate: the gRPC schema, compiled with `protox` so builds
  need no `protoc`.
- 24 built-in eggs (Minecraft, Valheim, Rust, Palworld, Counter-Strike 2,
  TeamSpeak 3, Mumble and more) seeded on start; they are read-only, and admins
  duplicate one to edit the copy's source. Each egg has a page with its
  variables, start command and images. `demand_eggs::with_identity` gives a
  copy its own UUID and name.
- Servers in the console: create a server from a catalogue egg with a name,
  runtime image, memory and the egg's variables, then change or delete it.
  A server's page has a banner with the game's icon, a short summary and
  Overview, Settings and Game tabs; forms are split into titled sections.
  Servers stay archived until machines arrive.
- `Variable::check` in `demand-eggs`: validates a value against the egg's
  Laravel rules; `regex:` rules keep a `|` inside their pattern.
- Games catalogue in the console (`/games`): admins import Pterodactyl and
  Pelican eggs by HTTPS link or file upload; everyone browses and searches them.
- `demand-eggs` crate: parses Pterodactyl `PTDL_v2` and Pelican `PLCN_v1` to
  `PLCN_v3` eggs, JSON or YAML, into one model; stable UUIDs for eggs without
  one; Wings-compatible `{{...}}` placeholders.
- Console overview as a bento grid: set-up steps, credits, play time, backups,
  servers and activity tiles; pill navigation and machine memory in the sidebar.
- Console UI: sidebar shell with Servers, Libraries, Machines and Storage
  pages, an onboarding overview and a new landing page, in English and Russian
  (`/ru`), on the tweakcn `supabase` theme.
- Control plane on the volt.rs `fullstack` base: accounts with email and
  OAuth sign-in, sessions, settings and an admin area, on SQLite by default.
- Cargo workspace, CI workflow, getting-started and configuration docs.
- Architecture documentation: components, domains, lifecycle, editions,
  deployment, roadmap and the first seven ADRs.

### Changed

- The control image defaults `AGENT_DOWNLOAD_URL` to the agent binaries of
  its own release.
- Registration is invite only by default: on an instance that already has an
  account, sign-up and OAuth sign-up of unknown addresses need an invite link.
  Switch to open registration on the admin page.
- Starting an automatic server, by the owner or a bridge, skips clouds whose
  entered credits are used up or expired, and is refused when none is left.
- A restore writes the egg's installed marker, so the installer no longer runs
  over restored files on a new machine.

- The top bar of signed-in pages is opaque with a bottom rule and shows the
  current page as breadcrumbs, instead of an empty translucent strip that
  banners scrolled through.

### Fixed

- The agent no longer ignores a server it removed once: a start or restore of
  the same id after a release from an own machine runs and reports again,
  instead of hanging in Starting.
- Domains: restoring a retired name after its zone is removed treats only
  the unique-name refusal as "taken" and passes other errors on, and the save
  after clearing retired names no longer fails an assignment that already
  succeeded.

- First boot of cloud machines: the Docker installer is downloaded before it
  runs, so a failed download stops the script, and the agent URL and join
  arguments are shell-quoted.
- A cloud instance is deleted when its record cannot be saved.
- A start queued while a machine wakes is delivered if the agent connects
  during the wake.
- The `demand-game-servers` security group is looked up in the default VPC,
  its rules are added again when missing, and two machines created at once no
  longer fail on the group.
- A join token typed in capitals is accepted.
- A join token stays valid when enrolment fails after it was taken.
- The copy button keeps keyboard focus after copying.
- S3 backup targets use only their own settings: the agent no longer picks
  up the machine's `AWS_ENDPOINT_URL`, `AWS_REGION`, `~/.aws` profile or EC2
  instance credentials, which could send an Amazon S3 target (no endpoint)
  to another endpoint or sign it with the machine's keys.

### Removed

- MongoDB support in `crates/control`; SQL only
  ([ADR 0008](docs/adr/0008-sql-only.md)).
