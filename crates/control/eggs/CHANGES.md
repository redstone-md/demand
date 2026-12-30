# What Demand changed in the built-in eggs

One entry for each egg that came from upstream and differs from it; [NOTICE.md](NOTICE.md) has the sources. The eggs
that joined in December 2026 are not listed one by one: their installers were rewritten to take a version from a
variable, stop on a failed download and keep worlds and settings when run again, and they got variables for the name,
players, passwords and rules.

Common to most of them: well-known default passwords are gone, numbers and choices have rules that Demand can check,
settings that never reached a config file do now, and the default server name is the game's.

- `7-days-to-die`: Slots can be changed; new settings for name, password, visibility, world, seed, size, save name,
  fights between players and the sandbox code of 3.0, passed on the command line only when filled in; ports, branch
  and protocol list got rules that fit.
- `abiotic-factor`: Own default name; join password may be empty; new admin password (made up for a new server) and
  world name; reinstalling no longer overwrites SandboxSettings.ini.
- `american-truck-simulator`: New password and slots (written to server_config.sii before the start); name up to 63
  characters as the game allows.
- `among-us-impostor`: .NET 10 image first, which current Impostor needs; the web port follows the server's port; new
  public address, without which only local players could join; an unknown version falls back to the right download.
- `archean`: Default name; lower bounds for numbers.
- `ark-survival-ascended`: New difficulty, experience, taming, gathering and platform settings, passed only when
  filled in; the map description names today's maps. RCON_PORT and ARK_ADMIN_PASSWORD are untouched (the password is
  made up for a new server).
- `ark-survival-evolved`: Admin password no longer "PleaseChangeMe" but made up for a new server; new PvE switch; map
  names up to 64 characters; ports and slots are whole numbers.
- `arma-3`: Slots rule that Demand checks.
- `arma-reforger`: New crossplay switch; slots up to 128 and name up to 100 as the game allows; admin password without
  spaces and made up for a new server; an empty frame limit no longer breaks the command line; the file check is a
  real switch (the image tests for 1, not for "true").
- `assaultcube`: Default name; passwords are quoted; slots 2 to 16; an unknown version falls back to the Linux
  download and not to the first file.
- `assetto-corsa`: The admin password was never set (the file used a variable that does not exist); the server name no
  longer overwrites the names of the race sessions; web port 8081 instead of empty.
- `assetto-corsa-freeroam`: Web port 8081 instead of empty; admin password of at least 8 characters as AssettoServer
  demands; slots up to 255; default name.
- `astro-colony`: Numbers are checked as numbers, slots up to 20, own default world name.
- `astroneer`: Owner number defaults to 0, which lets the server recognise the owner by name.
- `avorion`: Slots can be changed; new join password; every new server gets its own galaxy seed instead of one fixed
  in the template; reinstalling keeps server.ini; number rules.
- `barotrauma`: The server's port was not used at all, now the game and list ports are passed; new name, password,
  slots, public listing and play style.
- `beammp`: New tags and guest switch; reinstalling keeps ServerConfig.toml; bounds for slots and cars; longer
  description and map path.
- `black-mesa`: Longer map names; ports are numbers.
- `brickadia`: World names with spaces work.
- `classicube`: MAX_PLAYERS and PUBLIC are settings (the list was always on); name up to 64 characters; fixed fallback
  of the installer.
- `clone-hero`: The installer looked for a file name that no longer exists; it finds the current archive and its
  folder; default name.
- `colony-survival`: New join password; Steam port is a number.
- `conan-exiles`: Takes the Steam branch `conan-exiles-legacy`; without it the app installs Enhanced. New map, slots,
  admin password (made up for a new server), PvP, BattlEye, region, gathering and experience rates; RCON is on only
  with a password.
- `contagion`: New name, join password, RCON password (made up for a new server), difficulty, computer zombies,
  infection and all talk; maps come with their modes as suggestions; no fixed tick rate of 128.
- `core-keeper`: World mode offers all four modes instead of two; new password and season; world slot 0 to 29.
- `counter-strike-2`: Game type and mode are choices; slots and map rules; RCON password is made up for a new server.
- `counter-strike-source`: Server name, player slots, join password and remote console password added (written to
  cstrike/cfg/demand.cfg, which server.cfg runs).
- `cryofall`: The update switch is gone, because the image does not update the game.
- `cubic-odyssey`: The game mode is passed as -Gamemode, because the config file has no such line and the setting did
  nothing; 20 slots by default instead of 48; plain default name; password up to 32 characters.
- `custom-hlds-engine-game`: Name, slots and passwords added; the game can be changed by the owner; with the older
  game build the installer sets its old C++ library aside.
- `custom-rehlds-engine-game`: The same; uses the older Half-Life build ReHLDS needs; an update no longer checks
  files, which would overwrite ReHLDS; the installer picks the right download and sets an old C++ library aside, with
  which Half-Life did not start.
- `custom-source-engine-game`: The Steam number and game folder can be set by the owner, who could not set them
  although they are required; name, slots, passwords and updates on start added.
- `dayz`: The Steam login the download needs can be entered; map and whitelist added; a remote console password is
  made up for new servers; settings reach serverDZ.cfg (see "Platform").
- `ddracenetwork`: Slots, admin password and test mode added; plain default name; the installer picks one exact
  version.
- `dont-starve-together`: World settings are downloaded from raw files instead of GitHub web pages; join password,
  PvP, pause when empty and votes to kick added; the game mode is a choice; settings reach cluster.ini (see
  "Platform"); the start command is unchanged.
- `eco`: Server token added, the old login is optional; the web address is used; longer description; settings reach
  the config (see "Platform").
- `empyrion-galactic-survival`: Names up to 64 characters instead of 20; Telnet, which the console needs, can no
  longer be turned off; the seed is checked.
- `enshrouded`: The template's public passwords are replaced: every server gets its own admin password, the join
  password is a setting and the group Guest is removed; text and voice chat added; 16 slots by default instead of 24;
  the setting SAVE_NAME did nothing and is gone; the port players join, queryPort, is the server's own port.
- `et-legacy`: The installer finds the download on the changed etlegacy.com page again; name, slots, passwords and
  game mode added; no reserved slots.
- `euro-truck-simulator-2`: Description, greeting, password, slots, list visibility, friends only, traffic, damage,
  speed limiter and optional mods added.
- `factorio`: Slots can be changed; public list, account check, pause when empty and Space Age (off) added; a
  reinstall no longer fails on map settings that exist; empty instead of made-up login and token; the remote console
  uses port 27015 if none is set. Runs on ARM machines through box64.
- `fistful-of-frags`: The same four settings added (fof/cfg/demand.cfg); any map name is allowed; settings nobody can
  change are hidden.
- `fivem`: Longer license keys are accepted; plain default name; settings reach server.cfg (see "Platform").
- `foundry`: The world seed is written under its real name, mapseed; plain default name; settings reach the config
  (see "Platform").
- `foundry-vtt`: Admin password for the setup page added; a reinstall keeps the existing options; settings reach
  options.json (see "Platform").
- `frozen-flame`: The join password is optional; the installer starts with a valid first line and keeps the config on
  a reinstall; PvP, day length, multipliers and losses on death added.
- `garrys-mod`: The Steam token is optional; name, passwords, game mode, Workshop collection and updates on start
  added.
- `ground-branch`: Join password and greeting added; plain default name.
- `holdfast`: Slots and frame rate can be set by the owner, who could not set them although they are required; the
  address of another company's server is gone from the start command; the config comes from the game instead of a
  third-party repository; the region is a choice.
- `humanitz`: Plain default name; numbers and levels are checked and shown as choices.
- `hurtworld`: Added what players lose on death; names with a semicolon are refused, they would end the start command.
- `hytale`: Runs in the image of pelican-eggs, which asks its owner to sign in once instead of twice; name, slots,
  password and rules go to Server/config.json; the installer adds the Source Query plugin.
- `insurgency`: Added name, join password, slots and game mode; before only the map could be set.
- `insurgency-sandstorm`: Added the join password; tighter rules.
- `iosoccer`: Added name and join password; tighter rules.
- `just-cause-3-multiplayer`: No Steam login; the Steam library is put where the server looks for it, without which
  its network does not open; the installer fails when Steam delivers nothing; name, password and public list are
  settings.
- `kerbal-space-program-dmp`: Added slots and the cheat menu; new default name.
- `kerbal-space-program-lmp`: The Linux build that brings its own .NET; settings apply from the first start and stay
  on a reinstall; UPnP and the built-in web site are off; new time warp, greeting, public list, cheats, mod control
  and parts limit.
- `killing-floor-2`: The web page port was passed only when the page was off and with a broken "??"; added game mode,
  match length and join password; the web page can be switched on.
- `left-4-dead`: Added name, join password, game mode and difficulty; left-4-dead-2 installs the Linux files after the
  Windows ones, so the server also starts with updates off.
- `left-4-dead-2`: Added name, join password, game mode and difficulty; left-4-dead-2 installs the Linux files after
  the Windows ones, so the server also starts with updates off.
- `longvinter`: The installer cloned a GitHub repository that the developers gave up; it now installs Steam app
  1639880, moves old saves and settings along and starts the server itself; Game.ini is written by section; added
  cooperative play, chest time and daily copies.
- `midnight-ghost-hunt`: Maps with a space in the name (Ghost Ship) are quoted; lists for mode, region and bots.
- `mindustry`: Java 17 first (the current game does not run on 11); names with spaces or apostrophes work; settings
  for game mode, description, greeting, slots, pause without players; a restart continues the last autosave.
- `minecraft-bedrock`: New settings MAX_PLAYERS, PERMISSION_LEVEL and VIEW_DISTANCE, written to server.properties;
  plain default name. New switch WHITELIST, off by default, since the newest server has its allow list on; runs on ARM
  machines through box64.
- `minecraft-bungeecord`: Follows the redirect to the download. the installer writes a small config.yml when there is
  none, so the first start already listens on the server's port.
- `minecraft-canvas`: The newest stable build comes from version 2 of the project's API; the settings of
  `minecraft-folia`; the old jar stays until the new one is complete.
- `minecraft-cuberite`: The web panel password was "ChangeMe" for everybody; it is empty in the egg now and generated
  by the guide. New setting MAX_PLAYERS.
- `minecraft-curseforge-generic`: Java 21 comes first; the version fields that may stay empty are nullable, the FTB
  ones are checked as numbers.
- `minecraft-fabric`: Can install over an older version and reports a failed download. Java 25 comes first (needed
  from Minecraft 26.1). Install scripts untouched.
- `minecraft-forge`: Knows Minecraft versions numbered after the year and reports an install that did not finish.
- `minecraft-ftb`: Java 21 comes first; the version fields that may stay empty are nullable, the FTB ones are checked
  as numbers.
- `minecraft-ketting`: Rules for the version fields (one had none).
- `minecraft-levilamina`: Installed with `lip`, the project's own tool, which brings its Wine; the settings of
  `minecraft-bedrock` and a list of mods to install.
- `minecraft-limbo`: Java 21 added and first; the current build does not start on Java 17, the only one the egg had.
- `minecraft-modrinth-generic`: Java 21 comes first; the version fields that may stay empty are nullable, the FTB ones
  are checked as numbers.
- `minecraft-neoforge`: Knows Minecraft versions numbered after the year, takes beta versions and reports an install
  that did not finish. Java 25 comes first (needed from Minecraft 26.1). Install scripts untouched.
- `minecraft-paper`: "latest" takes the newest version with a stable build (26.3; it took the beta 26.4.1), and never
  a version older than the one the server already ran.
- `minecraft-purpur`: "latest" takes the version Purpur calls current, not an experimental one, with the same
  protection of existing worlds; Java 25 first.
- `minecraft-purpur-geyser`: As purpur; Bedrock players use the server's own port (geyserUdpPort=server); ViaVersion
  is installed, without it Geyser cannot join a server that is older than the newest Minecraft.
- `minecraft-quilt`: Takes a loader version, can install over an older one, reports a failed download and asks for the
  EULA. default Minecraft 1.20.2 replaced with 26.3; Java 25 first.
- `minecraft-spigot`: The installer asks Spigot which Java a version needs and downloads that one from Adoptium (it
  used Java 8 for 1.21 and later, so those builds failed); Java 25 first.
- `minecraft-tekkit-2`: Default v1.2.6, the recommended version.
- `minecraft-tekkit-smp`: MODPACK_VERSION may stay empty.
- `minecraft-the-1-12-2-pack`: The download redirected and the installer did not follow it, so nothing was installed;
  it uses servers.technicpack.net now, default 1.6.6.
- `minecraft-the-1-7-10-pack`: The same, default 0.10.15.
- `minecraft-velocity`: VELOCITY_VERSION did nothing (the script read another name), it works and is editable now;
  "latest" no longer takes snapshots; the empty but required USER_AGENT has a value; velocity.toml is made from the
  jar before the first start; Java 25 first.
- `minecraft-viaproxy`: The port was written to a file that did not exist yet, it is passed in the start command now;
  new settings TARGET_ADDRESS and TARGET_VERSION; fixed fallback of the installer.
- `minetest`: Did not start at all (the game was missing). The installer downloads the chosen game from
  content.luanti.org (minetest, mineclone2, mineclonia, nodecore, repixture, asuna, capturetheflag, or any other by
  author and name); the console shows the log; stops cleanly by ^C; admin name may stay empty; new settings for
  creative mode, damage, PvP, map generator and seed; dead addresses replaced.
- `mordhau`: Game.ini is patched as ini, so name and passwords already work on the first start.
- `multi-theft-auto`: Added name, slots, join password and frame limit through mtaserver.conf.
- `mumble`: Settings for the name, greeting, join password and SuperUser password; MAX_USERS is editable; the
  installer copied a config file that Alpine no longer has under that name; stops cleanly.
- `myth-of-empires`: Fixed a broken rule, tighter rules.
- `nazi-zombies-portable`: The project left the FTE engine, its file for FTE is gone and FTE crashes with the current
  game files; the egg installs the game's own Linux build and starts it as the server (Debian image, needed libraries
  next to it); removed PROTOCOL, added name and slots.
- `necesse`: Added owner and greeting; the save name may have spaces.
- `neverwinter-nights-enhanced-edition`: SAVE_SLOT did nothing, now it loads the save; the server refuses a level over
  40, so the default is 40 and higher stored values become 40.
- `night-of-the-dead`: Settings never reached the config file (server.environment is not a known placeholder); added
  slots, hardcore and protection of teammates.
- `nightingale`: The example config ships the passwords "changeme" and "letmein"; both passwords and the difficulty
  are now written into it; at most 8 players.
- `no-more-room-in-hell`: Added name, join password, difficulty and realism.
- `no-one-survived`: Settings never reached the config file (same placeholder); slots can be changed.
- `nova-life-amboise`: Slots, port and list name were fixed at the install, now they follow the settings; added the
  switch for the server list; the folder has a default.
- `openmp`: Downloads through the "latest" address in place of the GitHub API; added name, slots, join password,
  website and the RCON switch.
- `openra`: AUTH did nothing, it is wired; private servers never became "online" (the awaited line is printed only by
  public ones); broken rule of PASSWORD fixed; VERSION is visible; new setting RECORD_REPLAYS; plain names; fixed
  fallback of the installer.
- `openra-dune2000`: AUTH did nothing, it is wired; private servers never became "online" (the awaited line is printed
  only by public ones); broken rule of PASSWORD fixed; VERSION is visible; new setting RECORD_REPLAYS; plain names;
  fixed fallback of the installer.
- `openra-tiberian-dawn`: AUTH did nothing, it is wired; private servers never became "online" (the awaited line is
  printed only by public ones); broken rule of PASSWORD fixed; VERSION is visible; new setting RECORD_REPLAYS; plain
  names; fixed fallback of the installer.
- `openrct2`: Plain default name; MAX_PLAYERS 1 to 255; fixed fallback of the installer.
- `openttd`: Installs the newest stable game and graphics (16.0 and 8.0; were 13.0-RC2 and 7.1) instead of a fixed one
  and drops the ancient openttd.cfg with its fixed map seed; the game's own libraries are given to it (16.0 does not
  start without them); name and passwords also go to private.cfg and secrets.cfg, where versions from 12 on keep them;
  a restart continues the last game; settings for passwords, players, companies, climate, map size, seed, year, hills,
  breakdowns, disasters and autosave.
- `operation-harsh-doorstop`: The installer wrote the passwords "LetMeIn" and "cookies" (into a wrong folder);
  removed, name, slots and join password go into Game.ini; the first map can be changed.
- `palworld`: Has the variables `REST_API_ENABLED` and `REST_API_PORT`, which its config parser reads. added PvP,
  death penalty, experience, catch, spawn, loot, damage, hunger, weight, decay, hatching, day and night rates, raids,
  hardcore, guild and base limits, shuffled Pals, community list and players with mods; the startup writes whole
  numbers as decimals (the config tool refuses "2"), turns on all three PvP keys together, writes the crossplay list
  with Epic, clears the public address 0.0.0.0 and no longer passes the performance flags the docs advise against
  since 1.0; commas, brackets and quotes are refused in the name and description because they break the settings file.
  REST_API_ENABLED, REST_API_PORT, ADMIN_PASSWORD, RCON and the process name are as before.
- `path-of-titans`: The server ignored its port; the port, query port and name are passed properly; an empty GUID is
  made up once and kept; a Minecraft config patch was replaced by Game.ini with password, growth, quest rates and
  whitelist; the rules of the ports refused every port.
- `pavlov-vr`: RCON password "CHANGE_ME" removed; added name, slots, PIN, bots, map and mode; Shack editions can be
  chosen.
- `pixark`: The server name may contain spaces, the world has its own name and seed instead of following the server
  name, player slots can be edited.
- `plains-of-pain`: Default name of the game, player slots must be a whole number.
- `post-scriptum`: Default name (the game is now Squad 44), sensible limits for the slots.
- `project-zomboid`: The player limit was never passed to the game and now is; new settings for the public name, the
  join password, the server list and PvP; Java gets three quarters of the server's memory instead of a fixed size;
  updates on start are on by default.
- `puck`: Did not start any more: the program was renamed, its settings moved to `server_config.json` (one port
  instead of two) and it prints another line when ready. All three follow the current game; new settings for the
  server list and voice chat; the unused ping port is gone.
- `qanga`: Default name, port rule.
- `quake-live`: Default name, the server type is a choice of three, new setting for player slots.
- `redm`: New servers install the recommended build instead of the newest, player slots can be edited, default name.
- `resonite`: Steam login, password, guard code and the headless code were hidden although the install needs them; new
  settings for the world name, slots and who can join.
- `rimworld-together`: The installer matched several downloads and failed, it now takes the right one; the dead
  "verbose" setting is gone; new settings for name, description and the server browser; placeholders fixed.
- `rising-world`: Placeholders fixed; no default remote console password any more; new settings for slots, seed,
  peaceful mode, server list, whitelist and admins.
- `risk-of-rain-2`: Stray quotes removed from the default name.
- `runescape-dragonwilds`: Placeholder texts in the owner ID and the admin password are gone, both must be filled in.
- `rust`: Names, descriptions and links with an apostrophe or `&` no longer break the start; new settings for game
  mode, PvE, tags and updates; description no longer advertises Pterodactyl; limits for map size, seed and slots.
- `satisfactory`: Has the variable `SERVER_API_TOKEN`, which only Demand reads. placeholders fixed, so slots, timeouts
  and autosaves reach the game; new servers use the public branch by name; new switch for seasonal events;
  SERVER_API_TOKEN is unchanged.
- `scp-secret-laboratory`: New settings for the server name, player slots and friendly fire, written to the file of
  the server's port; empty leaves the file alone; the Steam app ID, which cannot be changed, is hidden.
- `scp-secret-laboratory-exiled`: `scp-secret-laboratory` with the files of an EXILED release, whose version is a
  setting; the game does not update by itself, since EXILED fits one version of it.
- `single-player-tarkov`: Installs again (all builds are pre-releases, the program and its config moved in SPT 4, it
  needs .NET 9 and prints another line when ready); the FIKA option is gone because such builds no longer exist.
- `skyrim-together`: Automatic party joining had no effect because of a wrong variable name; placeholders fixed;
  experimental syncs are off by default as in the game.
- `smalland-survive-the-wilds`: The start command used a fall damage setting that did not exist; it is added, with
  cross-platform play and immortal pets from the game's own start script; default name.
- `solace-crafting`: Had no settings; name, description, passwords, slots, admins, world and ports are now settings;
  no default admin password "password"; a reinstall keeps the config.
- `soldat`: The join password may be empty; new settings for time limit, friendly fire, realistic and survival mode.
- `soldat-2`: Settings go on the command line, because the game replaced the half-written config; it stops cleanly; no
  default passwords; the game no longer ends itself after 12 hours; new map cycle, votes and public list.
- `sonic-robo-blast-2`: The dedicated Linux server, built from the release's source when installed, instead of the
  Windows game in Wine; the password is the admin one, since the game has none for joining; new mode, first map,
  limits, lives and add-ons.
- `sons-of-the-forest`: No default join password "changeme"; the save slot accepts the numbers the game really uses.
- `soulmask`: Passwords with special characters are quoted; new PvE switch; more room for extra options.
- `sourcecoop`: The pinned SourceMod build was removed from its site, so the install failed; `latest` is the default
  and a missing build falls back to it; the Half-Life 2 options are hidden because the start command only runs Black
  Mesa; placeholders fixed.
- `space-engineers`: Slots and save interval are real number ranges (the old rules counted digits); neutral default
  names spelled right.
- `space-engineers-torch`: Game mode, slots and autosave were written to a path that does not exist and now go to the
  world's own files; default name.
- `space-station-14`: Config is edited as sections (`ini`), since the old patch wrote unresolved placeholders and
  never set the account check; the slot setting now is the real player cap (30, was the network limit 256) and can be
  edited; tick rate 30 as in the game; added description, public listing, host player, whitelist and round type.
- `squad`: Yes/no settings are switches, slots and reserved slots are numbers.
- `starbound`: Steam login and password can be entered (they were hidden, so no install could work); added server name
  and player slots.
- `starrupture`: Placeholders that Demand never filled in (`server.environment.`) are fixed; rules for the save
  interval and the save file.
- `stationeers`: Default start condition did not pass its own rule; conditions of all planets; no preset join password
  ("change") or admin secret ("changechange", now made up by Demand); start place works on every planet.
- `stationeers-bepinex`: BepInEx 5.4.23+ has another file name and folder layout, so the install failed; both layouts
  now start. Same start command as the plain egg (`-file start`, today's planet names); join password visible and
  quoted; added difficulty, start conditions and start place.
- `stormworks-build-and-rescue`: Steam app 1247090 holds only a stub ("the dedicated server has been moved"), the
  server now comes with the game (573090), which needs a Steam account that owns it: added Steam login, plus server
  name, password and slots; port and these values are written to `server_config.xml` before each start.
- `subnautica`: Unresolved placeholders fixed; no preset admin password (made up by Demand); a changed save name no
  longer stops the start; a wrong Nitrox version falls back to the Linux build; added PvP and player slots; install
  path hidden.
- `sunkenland`: Makes its own world on the first start, where every server got the same downloaded one; no default
  password; region is a list; new difficulty, raids, survival, PvP, loot, autosave and admins.
- `sven-co-op`: Region is a list, slots are whole numbers, longer server name allowed.
- `swords-n-magic-and-stuff`: Rules for the owner's SteamID, slots, reset days and time; slots can be edited; owner
  optional.
- `team-fortress-2`: Added server name, slots, join password and remote console password; the Steam token is optional;
  map names up to 64 characters.
- `teamspeak-6`: New setting TSSERVER_QUERY_ADMIN_PASSWORD; the server gets the stop signal itself, so it stops
  cleanly. Runs on ARM machines through box64.
- `teamspeak3`: TS_VERSION accepts longer numbers (3.13.10 and later). Runs on ARM machines through box64.
- `terraria`: A new world is classic, not journey (only journey characters could join); longer seeds and names; usual
  NPC stream value 60; versions the wiki does not list are taken from terraria.org.
- `terraria-tmodloader`: Difficulty was never written (unresolved placeholder); a chosen version was always replaced
  by the newest; world names with spaces; slots can be edited; added world seed.
- `terraria-tshock`: .NET 9 image first (TShock 6 needs it); world names with spaces; size, slots and version can be
  edited; added join password and world seed.
- `terratech-worlds`: Added the planet (Niburu, Phaeton).
- `the-bus`: Unresolved placeholders fixed; admin password made up by Demand; slots 1 to 64.
- `the-forest`: No preset admin password (made up by Demand); slots and VAC have real rules; added save slot, enemy
  modes, tree regrowth, building destruction and cheats.
- `the-front`: Password quoted; rules for tags and save name.
- `the-isle`: Unresolved placeholders fixed, `Game.ini` edited as sections (missing keys are added); the script used
  two settings that did not exist (password switch, admin); no preset password and Discord; added growth speed and AI
  animals.
- `the-lord-of-the-rings-return-to-moria`: The server told players the address 0.0.0.0, now `auto`; default world
  name; added world type and seed.
- `the-ship-murder-party`: Map name rule.
- `trackmania`: Unresolved placeholders fixed; join passwords optional; slots can be edited.
- `unturned`: Steam token and password optional; added map, slots, difficulty, PvE, camera, owner and cheats.
- `v-rising`: Clan size and admins are settings; no fixed RCON password (was "somepassword"); server name default;
  installer retries SteamCMD.
- `v-rising-bepinex`: Settings never reached the config file (`{{server.environment.X}}` is not known to Demand);
  difficulty, clan size and admins added; preset list replaced by the real one; list flags of the current game; no
  fixed RCON password; the installer deleted the `dotnet` folder BepInEx runs on, so mods never loaded.
- `valheim`: World preset, combat, death, resources, raids, portals, four world keys, admins and allowed players are
  settings now; empty password default (was a fixed one), limits on backup values, installer retries SteamCMD and
  fails when the game is missing.
- `valheim-bepinex`: The same new settings; installer reported errors through an undefined command and went on, and
  ignored the beta branch.
- `valheim-plus`: The same new settings; start command used Doorstop 3 variables while the mod ships Doorstop 4, so
  the mod did not load; dead FILTER removed; download falls back when the GitHub API refuses; installer fails on a
  broken archive.
- `veloren`: Settings now reach the config; player slots, battle mode, group size and day length added; METRICS_PORT
  removed (the game no longer has it); own config template instead of an upstream one with outdated fields; the unused
  game client is deleted.
- `venice-unleashed`: Server name default; player limit without an invented ceiling; port rules up to 65535.
- `vintage-story`: Name, description, greeting, password, whitelist, listing, PvP, play style, seed and world size
  added through `--withconfig`; failed installs now fail.
- `voyagers-of-nera`: Config path lacked `BoatGame/` and one placeholder had a typo, so no setting was applied after
  the install; empty password default (was a fixed one); names may contain spaces.
- `windrose`: Settings now reach the config; invite code generated (was "server1" for everybody); WORLD_NAME and
  WORLD_PRESET_TYPE removed, nothing used them; `PROTON_USE_WINED3D=1` in the start command, because the server
  crashed in Direct3D 12 without a graphics card.
- `wreckfest-2`: Description added; the fixed app id can no longer be edited.
- `wurm-unlimited`: Player slots can be edited; passwords are quoted in the start command; admin password generated.
- `xonotic`: Name, greeting, listing, game mode, bots, bot skill and remote console password added through a
  settings.cfg that runs server.cfg first; https download; installs the chosen release and no longer replaces it with
  a nightly build.
- `zombie-survival-game-online`: Settings now reach the config; an empty password means no password (default was a
  misspelt "NoConiguredPassword", which became a real password); no fake Steam token.
