# Saves and maps

A server can keep several worlds and play one of them. The **Saves** tab
(`/servers/[id]/saves`, module `crates/control/server/saves`) lists the save in
play and the stored ones: switch, make an empty one, duplicate, rename, delete,
or import one from an archive. Minecraft Java servers also get **Maps**, a
catalogue that installs a world as a new save. The tab needs the `server.files`
capability; restarting the server for a switch also needs `server.power`.

## On disk

Everything lies in the server's data directory, so stored saves are part of its
backups and move with it. The control plane keeps nothing in its database.

| Path | Holds |
|---|---|
| `.demand/saves/<id>/save.json` | the save's name, dates, seed, its egg variables and where a map came from |
| `.demand/saves/<id>/data/<part>` | the files of a stored save; the one in play has none |
| `.demand/saves/active.<id>` | an empty file whose name says which save is in play |
| `.demand/saves.json` | the folders an owner chose for a game Demand does not know |
| `.demand/uploads/`, `.demand/incoming/` | an upload and an archive being unpacked; deleted after |
| `.demand/kept/` | files that belong to the server, not the save, during an exchange |

## Switching

A switch renames folders, so its time does not depend on the size of the world.
The live files, the stored ones and the `active.<id>` marker change places in one
`MovePaths` request, which does all of it or nothing. If the process dies between
the steps of that request, the next look at the tab, while the server is stopped,
finds files left in the active save and moves them back. If the game wrote a new
world in their place meanwhile, that one becomes a save called "... (recovered)".
Nothing is ever written over.

1. A running server is stopped as with the Stop button, after the page asked. The
   switch waits until the machine reports it stopped and an after-stop backup ended.
   If other servers already hold the room its restart needs, nothing is stopped and
   the switch fails with their names.
2. The save's egg variables (`WORLD`, `SERVER_MAP` and others) are set, and for a
   Minecraft world that is yet to be generated its seed in `server.properties`.
3. The folders change places.
4. The server starts again if it ran. If the start fails, the switch stays done and
   the page says why the server is off.

One change of a server's saves runs at a time. Starts are refused while files move;
a player who knocks on the bridge then is remembered, and the server starts once the
change ends. A change is refused while a start is on its way, a backup or a restore
runs. Long changes are
background jobs of the control plane that the page polls (`save_job`).

## Where games keep their saves

`crates/control/eggs/saves.json` names the files and folders by egg. A path may
hold egg variables, such as `{{WORLD_NAME}}`. Only games whose paths follow from
the egg's own settings or the game's documentation are listed.

| Field | Meaning |
|---|---|
| `eggs` | names of built-in eggs; a test checks that each exists and fills its paths |
| `parts` | the save's files and folders: `id` names one in storage, `path` says where it is live |
| `parts[].holds`, `tail` | how an import finds the part in an archive: a file it has, or the end of its path |
| `parts[].inside` | a file of a world's own folder, for games that keep one folder per world, such as Valheim since 1.0; the folder's name is the world's |
| `keep` | files inside them that stay with the server |
| `variables` | egg variables that belong to the save |
| `name` | the file whose name is the world's name, with the variable that loads it or the name to give it |
| `file` | the game keeps a save as one packed file, such as Factorio's ZIP: an import takes it as it is |
| `fresh: false` | the game does not start without a world, so there is no empty save |
| `archive: false` | an archive cannot be imported |
| `seed` | new worlds take a seed |
| `folder` | the game needs the empty folder to be there |

Minecraft Java servers (any egg with `server.properties`) have a rule of their own:
the world folder named by `level-name` and its `_nether` and `_the_end` folders.
For every other game the tab asks which folders hold the save; the choice can be
changed until a second save exists.

## Import

The browser sends a ZIP in parts, because one request holds 8 MiB. The agent unpacks
it into an empty folder: an entry that points outside refuses the whole archive,
links are skipped, and the size and number of files are limited. Then the save is
looked for as deep as it lies: a Minecraft world is a folder with `level.dat`, and
every world found becomes a save; other games are recognised by their folders and
files. A world without a name of its own takes the archive's.

Saves are not offered for download yet: files are read in pieces of up to 1 MiB and
the agent cannot pack a folder. Backups hold every save, and
**Files** hands out single files.

## Maps

The catalogue is CurseForge's "Worlds" class (`classId` 17). It needs a
[CurseForge key](modpacks.md#the-curseforge-key), which official images bring along; without
one the page explains how to get it, and importing a ZIP works all the same. Modrinth has no worlds.

- It opens filtered by the server's Minecraft version: the one it is set to, else
  the one Paper recorded, else the one its world was last played on.
- For each file the page says whether it was made for this version, an earlier one
  (the server updates the world) or a later one (it cannot load).
- Some authors allow downloads only on CurseForge itself. The page then links to the
  file and to the import.
- As CurseForge's terms ask, no answers or pictures are kept. An installed map
  remembers its source, project id, file id and name in `save.json`, nothing else.
- The control plane resolves the download address with the key; the agent gets only
  the address behind it, checks the SHA-1 and unpacks the file.

## For agents

Every action is an MCP tool: `list_saves`, `create_save`, `switch_save`,
`duplicate_save`, `rename_save`, `delete_save`, `import_save`, `search_maps`,
`map_details`, `install_map`; `save_job` follows the ones that take longer.
