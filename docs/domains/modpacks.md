# Modpacks

A Minecraft: Java Edition server can be made from a modpack of Modrinth or
CurseForge, or from an `.mrpack` file you upload. The person picks the pack, a name, memory and a machine; the mod
loader, its exact version, the game version and the Java image come from the pack.
Modrinth works without setup, CurseForge needs a key. The module is
`crates/control/server/packs`.

| Page | What it does |
|---|---|
| `/servers/new/in/[game]/packs` | the catalogue: search, source, category, loader, game version, order |
| `/servers/new/in/[game]/packs/[source]/[project]` | the form of a new server; `?version=` picks a version. The source is `modrinth`, `curseforge` or `file` |
| `/servers/[id]/plugins` and `/servers/[id]/settings` | the server's pack: version, whether a newer one is out, changing it |

| Action | What it does |
|---|---|
| `search_packs` | the catalogue; when one source fails the other still answers |
| `read_pack`, `pack_versions`, `pack_changelog` | one pack |
| `plan_pack` | what a version needs: loader, mods, size, memory, what is left out or blocked |
| `create_pack_server` | makes the server |
| `check_server_pack` | whether a newer version is out |
| `update_server_pack` | sets another version, with a snapshot first when asked |

| `upload_pack_part`, `finish_pack_upload`, `discard_pack_upload` | an `.mrpack` sent in parts of up to 8 MiB |

All of them are MCP tools as well. The generic eggs that install a pack by its
project id stay, and FTB packs are installed only by theirs.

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
2. It leaves out mods that run only in the player's game: those Modrinth marks as
   unsupported on servers, and, where the author did not publish the files for
   servers, those whose own metadata in the jar says so and that no other mod
   needs. The console names them.
3. It removes files of the previous version, then writes the new ones. Files that
   you or the game changed stay, and so does everything the pack never had, such as
   worlds. The console names what was kept.

An install that is cut short continues at the next start. A version with another
loader or game version runs the loader's installer again first.

A CurseForge version with a server pack is installed from that; otherwise from its
manifest. When mods in the manifest may be downloaded only by CurseForge's own app
and Modrinth does not have the same file, the server is not created, and the page
lists those mods with links.

Downloads come only from the file servers of Modrinth and CurseForge and from
GitHub and GitLab, which Modrinth's pack format allows.

Suggested memory follows the number of mods, from 3 GB to 12 GB
(`packs/domain/memory.rs`). The owner can change it.

## Your own .mrpack

"Upload .mrpack" on the catalogue page takes a file of up to 1 GiB, as Modrinth App,
Prism Launcher and others export it. The panel checks that it is a pack it can install
and opens the usual form. A pack that lists files from sites other than the ones above is
refused, and so is a CurseForge export, which has another format.

The file lies in `PACKS_DIR` on the panel, named by its SHA-512, and that digest is both
its project and its version for the actions above. It stays while a server uses it: another
machine needs it to install the pack, and the players' launcher to list its files. A file no
server uses goes after a day, or earlier when such files take more than 8 GiB. Clean-up runs
at the panel's start and after each upload.

Agents get the file through their gateway connection with the `Fetch` call, so a machine
does not have to reach the panel's website. The agent needs `FEATURE_GATEWAY_FILES`; an
older one gets a refusal that asks to update it.

There is no source to ask for updates. To change the version, upload the new file on the
server's page; the change then works as below. Going back to an older version means
uploading it again.

## Changing the version

An update is offered when a newer version exists for the same game version and
loader, and a beta only to someone who runs a beta. Any version can be chosen by
hand. The change happens at the next start. With a storage connected and the server
stopped, a snapshot can be taken first; if it fails, the version stays.

## The CurseForge key

CurseForge's API needs a key. Each instance uses its own: create one for free at
[console.curseforge.com](https://console.curseforge.com), then either

- set `CURSEFORGE_API_KEY` for the control plane, or
- paste it on the Admin page. Demand checks it with the API and stores it sealed
  with the master key; it is never sent back to the browser.

The variable wins when both are set, and an empty one counts as unset. The key
contains `$`, which `.env` files, shells and Docker Compose expand: put it in
single quotes in `.env` and in a shell, and write `$$` for each `$` when it
stands directly in a compose file.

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
