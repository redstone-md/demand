# Modpacks

A Minecraft: Java Edition server can be made from a modpack of Modrinth,
CurseForge, Feed The Beast (FTB) or Technic, or from an `.mrpack` file you upload. The person picks the pack, a name, memory and a machine; the mod
loader, its exact version, the game version and the Java image come from the pack.
CurseForge needs a key, which official images bring along; the others work without setup. The module is
`crates/control/server/packs`.

| Page | What it does |
|---|---|
| `/servers/new/in/[game]/packs` | the catalogue: search, source, category, loader, game version, order |
| `/servers/new/in/[game]/packs/[source]/[project]` | the form of a new server; `?version=` picks a version. The source is `modrinth`, `curseforge`, `ftb`, `technic` or `file` |
| `/servers/[id]/packs` | the catalogue for an existing server |
| `/servers/[id]/plugins` and `/servers/[id]/settings` | the server's pack: version, whether a newer one is out, changing it |

| Action | What it does |
|---|---|
| `search_packs` | the catalogue; when one source fails the others still answer |
| `read_pack`, `pack_versions`, `pack_changelog` | one pack |
| `plan_pack` | what a version needs: loader, mods, size, memory, what is left out or blocked |
| `create_pack_server` | makes the server |
| `change_server_pack` | gives a server another pack, with the choices under [Another pack](#another-pack) |
| `check_server_pack` | whether a newer version is out |
| `update_server_pack` | sets another version, with a snapshot first when asked |
| `upload_pack_part`, `finish_pack_upload`, `discard_pack_upload` | an `.mrpack` sent in parts of up to 8 MiB |

All of them are MCP tools as well. The built-in eggs that install a pack by its id are
hidden from the library and from the choice of a server program; servers that run one keep
it, and an admin's own copy of one is shown.

## Sources

| Source | What the catalogue shows | What the server gets |
|---|---|---|
| Modrinth | packs that can run on a server | the version's `.mrpack` |
| CurseForge | all packs; those whose authors forbid other programs are marked | the server pack, or the manifest |
| FTB | packs with a version for Minecraft 1.7.10 or later | the files of FTB's own list, without those it marks as client-only |
| Technic | packs whose authors link a ZIP with server files | that ZIP |

FTB's API has about a hundred packs and no filters, so the panel keeps the whole list in
memory for an hour and searches it itself. Technic's finds packs by name only: its tab has no
filters, and "All" asks it only when no filter is set. With an empty search it lists what
people play now.

## Installing

A server made from a pack has a row in `server_packs`: source, project, version,
their names, the loader and the machine that has the version installed. The pack's
list of files is not stored: the first start on a machine asks the source for it and
puts it into `ServerSpec.pack`, later ones send only the pack's id and work without
the source. An agent without `FEATURE_PACKS` gets a refusal that asks to update it.

The loader's own built-in egg (Fabric, Quilt, NeoForge or Forge) installs the
loader version of the pack. The agent then installs the pack before the server
starts, and remembers in `.demand/pack.json` which one it is and the SHA-1 of
every file it wrote:

1. It downloads up to 8 files at a time into `.demand/pack` and checks their
   digests. Nothing of the server changes until all of them are there, and files
   already downloaded or already in place are not fetched again.
2. It leaves out mods that run only in the player's game. An `.mrpack` that marks some
   files as unsupported on one side tells the sides apart, and is followed to the letter.
   Many programs write "required" for every file, though; from such a pack, and from the
   other sources, go the mods Modrinth marks as unsupported on servers and, where the
   author did not publish the files for servers, those whose jar says so
   (`"environment": "client"`, `clientSideOnly`) and that no other mod needs. The
   console names them.
3. It removes files of the previous version, then writes the new ones. Files that
   you or the game changed stay, and so does everything the pack never had, such as
   worlds. The console names what was kept.

An install that is cut short continues at the next start. A version with another
loader or game version runs the loader's installer again first.

A CurseForge version with a server pack is installed from that; otherwise from its
manifest. When mods in the manifest may be downloaded only by CurseForge's own app
and Modrinth does not have the same file, the server is not created, and the page
lists those mods with links.

Downloads come only from the file servers of Modrinth, CurseForge and FTB and from
GitHub and GitLab, which Modrinth's pack format allows.

Suggested memory follows the number of mods, from 3 GB to 12 GB;
for Technic packs, whose mods are not known, the game version
(`packs/domain/memory.rs`). The owner can change it.

An agent without `FEATURE_PACK_SOURCES` cannot install FTB and Technic packs and gets a
refusal that asks to update it.

### Technic

A Technic pack is a ZIP its author made for servers, with the loader inside, on any site. The
panel never loads it. The built-in egg `minecraft-technic.json` does, in the installer's
container on the machine: it unpacks the ZIP, finds the jar the author's start script names, or
runs the loader's installer when the ZIP has only that, and writes the files it put in place
into `.demand/installer.files`. The agent takes that list into `.demand/pack.json`, so the next
version, or a pack of another source, removes them the same way. Files that are there already
stay.

Links to pages, cloud folders such as Mega, and archives other than ZIP are not offered.
Technic hands out only the newest version of a pack. Players install it from Technic's own
launcher; the [launcher of Demand](launcher.md) cannot give it to them.

## Your own .mrpack

"Upload .mrpack" on the catalogue page takes a file of up to 1 GiB, as Modrinth App,
Prism Launcher and others export it. The panel checks that it is a pack it can install
and opens the usual form. A pack that lists files from sites other than the ones above is
refused, and so is a CurseForge export, which has another format.

The file lies in `PACKS_DIR` on the panel, named by its SHA-512, and that digest is both
its project and its version for the actions above. It joins the uploader's own packs. It stays
while somebody keeps it or a server uses it: another machine needs it to install the pack, and
the players' launcher to list its files. Other files go after a day, or earlier when they take
more than 8 GiB. Clean-up runs at the panel's start and after each upload.

Agents get the file through their gateway connection with the `Fetch` call, so a machine
does not have to reach the panel's website. The agent needs `FEATURE_GATEWAY_FILES`; an
older one gets a refusal that asks to update it.

There is no source to ask for updates. To change the version, upload the new file on the
server's page; the change then works as below. Going back to an older version means
uploading it again.

## Your own packs

The source "Mine" of the catalogue (`search_packs` with the source `file`) lists the packs an
account uploaded or saved from its servers, from the table `saved_packs`. Nobody else sees
them. Each can become a server, be put on an existing one, be downloaded as an `.mrpack`
(`GET /api/packs/[id]/file`) or be deleted; servers made from it keep their file. An account
keeps up to 50 packs and 10 GiB.

"Save as a pack" on a server's Mods tab (`save_server_pack`, for members who may change its
files) makes such a pack of the server as it is now. It runs in the background, and
`pack_save` follows it. The server may run meanwhile. The pack has:

- the enabled mods. Those on Modrinth, and those the server's pack took from an address anyone
  may use, are listed with their address; the others go into the file.
- `config`, `defaultconfigs`, `kubejs`, `scripts`, `openloader`, `global_packs`,
  `patchouli_books`, `coremods`, `datapacks`, `resources`, `structures`, `resourcepacks`,
  `shaderpacks` and `options.txt`, as they are. Configs may hold passwords, which the dialog
  says.
- mods only players need, from the pack the server was made of. Of CurseForge and FTB packs
  they are looked up on Modrinth by digest, and the owner is told when some are missing.

The world, the lists of players, `plugins` and `server.properties` stay out. The agent packs
the files into `.demand/pack-export.zip` (2 GiB at most, unpacked), the panel copies it, adds
the index and checks the result like an upload. The agent needs `FEATURE_ARCHIVES`; an older
one gets a refusal that asks to update it.

## Mods that break the start

What a pack says about its mods is often wrong, so the start itself decides, also on servers
without a pack. When Forge, NeoForge or Fabric gives up before the server is ready and names the
mod that failed, the agent renames that jar to `.jar.disabled` and starts the server again
(`crates/agent/src/servers/mend.rs`), up to 10 times in a row. The console says which mods went,
the crash is kept under "Last crash", and the Mods tab turns them on again. An update of the pack
leaves them off as long as the file keeps its name.

The server stays down, as after any crash, when

- a mod that stays needs the broken one, or no jar in `mods` has the id the loader named;
- the world was already played with the mod: without it its blocks and items would be gone for
  good. Forge and NeoForge list a world's mods in `level.dat`; Fabric does not, so there it takes
  a server without a world;
- the memory or the disk was full, or a mod needs a newer Java.

Mods that need another mod which is missing are not touched: the loader names what to add.

## Changing the version

An update is offered when a newer version exists for the same game version and
loader, and a beta only to someone who runs a beta. Any version can be chosen by
hand. The change happens at the next start. With a storage connected and the server
stopped, a snapshot can be taken first; if it fails, the version stays.

## Another pack

Every Minecraft: Java Edition server can get another pack, also one that had none. The
catalogue at `/servers/[id]/packs` is the same as for new servers, with the server's own
`.mrpack` upload. The next start installs the pack with its loader, game version and Java.

Before that the owner chooses what happens to a stopped server's files:

| Choice | What it does | Default |
|---|---|---|
| Snapshot | a snapshot to the server's storage; if it fails, nothing changes | on, with a storage |
| New world | an empty [save](saves.md) named after the pack is put in play; the world of before stays in the list | on |
| Old mods and settings aside | `mods`, `coremods`, `config`, `defaultconfigs`, `kubejs`, `scripts`, `openloader`, `global_packs` and `patchouli_books` move to `old-packs/<time>/`; the owner deletes them when they are no longer needed | on |
| Memory | raised to what `plan_pack` suggests, never lowered | on, when the server has less |

`plugins`, the lists of players and `server.properties` stay, except a `server.properties` the old
pack brought and nobody changed. A server whose files are only in
its backup has to run once first.

## The CurseForge key

CurseForge's API needs a key. Official images have one built in, so nothing has to be set up.
To use your own, or in an image you build yourself, create one for free at
[console.curseforge.com](https://console.curseforge.com), then either

- set `CURSEFORGE_API_KEY` for the control plane, or
- paste it on the Admin page. Demand checks it with the API and stores it sealed
  with the master key; it is never sent back to the browser.

The variable wins over a stored key, that one over the built-in one, and an empty variable
counts as unset. The key
contains `$`, which `.env` files, shells and Docker Compose expand: put it in
single quotes in `.env` and in a shell, and write `$$` for each `$` when it
stands directly in a compose file.

The built-in key comes from the repository secret `CURSEFORGE_API_KEY` of the release build and is
not in the source. For your own image, pass a file that holds only the key:
`docker build --secret id=curseforge_api_key,src=key.txt -f deploy/docker/Dockerfile.control .`
Whoever has the image can read the key out of it. When CurseForge revokes it, catalogues of
instances without a key of their own stop working until they update or get one.

CurseForge's [API terms](https://support.curseforge.com/support/solutions/articles/9000207405)
forbid sharing the key and keeping data the API returned. So do not publish the
key or send it to others, and Demand keeps no copy of answers: identical requests
that run at the same time share one, and the next one asks again. Agents never
get the key. Files of authors who forbid downloads by other programs have no
download address; Demand does not guess one.

## The client

`crates/control/server/curseforge` is used by every module that needs
CurseForge: `ctx.state::<CurseForge>().service` has search, projects,
descriptions, files (by project or by id), changelogs, categories and
`direct_url`. CurseForge's download host wants the key, so `direct_url` asks it
from the control plane and returns the address it redirects to; that one goes to
the agent. Descriptions and changelogs are HTML by strangers: pass them through
`app::markup::clean_html` before they are shown. Without a key the calls answer
with a message that says an admin has to add one.
