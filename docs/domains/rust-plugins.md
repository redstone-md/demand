# Rust plugins

A Rust server loads plugins through **Oxide** (uMod) or **Carbon**; the egg's
`FRAMEWORK` variable names which, and its start command installs it at every
start. The **Plugins** tab works on such a server the way it does for
[Minecraft](servers.md#plugins-and-mods), with the differences below. The code is
the `plugins` module; what is Rust's own is in `application/{rust,settings,permissions}.rs`
and `domain/{umod,source,console,settings}.rs`.

| Framework | Plugins | Settings |
|---|---|---|
| Oxide, uMod | `oxide/plugins/` | `oxide/config/` |
| Carbon and its builds | `carbon/plugins/` | `carbon/configs/` |

A server with `FRAMEWORK` set to `vanilla` offers the choice between the two
(`set_framework`). Moving from Oxide to Carbon makes the start command verify the
game once, because Oxide replaces the game's own files.

## New engine

`FRAMEWORK` set to `new-engine` runs the public test of the game's own engine: the start command moves the
installation to the Steam branch `new-engine`, and any other value moves it back. Steam downloads several gigabytes
for each move and keeps the branch on later updates. The world, the console, the player count and the stop work as on
the usual server (tried with build 27502332, both ways with one world). Plugins do not: Oxide and Carbon have separate
builds for this engine, which Demand does not install yet. The switch replaces the game's files only, so a
[save](saves.md) made before it is the way back if the world is damaged.

## Installed plugins

A plugin is one `.cs` file named after its class. From its source Demand reads the
title, author, version, the plugins it needs (`// Requires:`) and the permissions it
registers; the source is read again only when its size or time changed. uMod is asked
about each plugin by class name. A plugin is up to date when its SHA-1 is the one uMod
lists; a newer version there is offered as an update. When the author named in the file
is not uMod's, the plugin counts as *manual* and is never replaced by the one of the
same name.

A plugin the running game could not load is marked **Not loaded** with the reason from
the console: a compile error, or the missing plugin. **Load again** in its menu (`reload_plugin`) tries
once more without a restart.

## Catalog and installs

The catalog is `umod.org/plugins/search.json`, limited to Rust, sorted by downloads,
update, publication or name. uMod has only the newest version of a plugin and no
changelogs. An install downloads the file to the control plane, checks it against the
SHA-1 uMod lists (a plugin without one is refused), installs the plugins it requires
first, and writes the files through the agent. A required plugin that the server has
disabled is only enabled, never replaced. Plugins it only works together with are shown, not installed.

uMod is called only from the control plane, over HTTPS, with a User-Agent, a timeout and
a cache. Uploads take `.cs` files.

## Changes reach the running game

Oxide and Carbon load a new or changed file by themselves. For the rest Demand sends a
console command: disabling and removing unloads the plugin, enabling loads it, saved
settings reload it (`oxide.unload`, `oxide.load`, `oxide.reload`, or `c.` for Carbon). On
a stopped server the change applies at the next start.

## Settings

The settings are the JSON file a plugin writes when it first loads. Demand shows it as a
form: every value under its group, with a switch, a number, a text or a list by its type.
A saved form changes only those values and keeps the order of the file and its other
values; a value of another type is refused, because a plugin drops its whole file over
one. The file can also be edited as text. Both are refused when the file changed since it
was opened: the agent compares its SHA-256 as it writes, and replaces the file in one step. Two limits stay: a write
of the game itself in that same instant is lost, and an agent before 0.2.2 does not compare, so only changes made
before the save are noticed.

Settings can hold passwords and webhooks, so through [MCP](../api.md#mcp) reading them needs a
token that may see secrets.

## Permissions

The game keeps permissions in memory and writes them out by itself, so Demand reads and
changes them through the console of the running server: for the groups `default`
(every player) and `admin`, and only permissions the plugin registers. A change counts
when the game confirms it. The game prints all permissions of a group in one line. Agents
before 0.2.2 cut it at 1,000 characters; Demand then asks to update the agent instead of
showing a part of the list.
