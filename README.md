<div align="center">

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero-en.webp">
  <img src="docs/assets/hero-en-live.webp" alt="Demand: game servers that sleep until a friend joins" width="100%">
</picture>

**English** · [Русский](README.ru.md)

[![Release](https://img.shields.io/github/v/release/redstone-md/demand?label=release&color=006239)](https://github.com/redstone-md/demand/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/redstone-md/demand/ci.yml?branch=main&label=CI)](https://github.com/redstone-md/demand/actions)
[![License](https://img.shields.io/badge/license-AGPL--3.0-006239)](LICENSE)

Demand runs game and voice servers only while people play. A server wakes when
a friend joins, and backs itself up and goes to sleep when the last one leaves.
Free cloud credits, a small VPS or the PC at home then last for months of
evenings with friends.

**[Website](https://redstone-md.github.io/demand/) · [Quick start](#quick-start) · [How it works](#how-it-works) · [Documentation](docs/README.md) · [Changelog](CHANGELOG.md)**

</div>

## Table of contents

- [How it works](#how-it-works)
- [The panel](#the-panel)
- [Features](#features)
- [One address, any machine](#one-address-any-machine)
- [Quick start](#quick-start)
- [Status](#status)
- [Project structure](#project-structure)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## How it works

<img src="docs/assets/day-en.webp" alt="A day of one server: it sleeps, wakes at 19:00 when a friend joins, and sleeps again at 22:00. It ran for 3 hours instead of 24." width="100%">

1. **A friend joins** the usual address. In Minecraft they wait on a small island and are taken to the server by themselves; in other games they join again once it runs.
2. **Demand picks a machine:** yours first, for free, then one it creates in your cloud account.
3. **Everyone leaves,** the server stops, and an encrypted backup goes to your storage. A cloud machine can be deleted until next time, or keep its disk for a faster start.

In Minecraft Java, Rust and Valheim you can choose who may wake a server: everyone, or only the
players you list. In other games any connection does.

## The panel

<img src="docs/assets/panel-en.webp" alt="The list of servers in the panel, and the console of a running Minecraft server on a phone" width="100%">

<table>
<tr>
<td width="50%"><img src="docs/assets/source/shots/console-en.webp" alt="The console of a running server with its load and players"></td>
<td width="50%"><img src="docs/assets/source/shots/games-en.webp" alt="The catalogue of games"></td>
</tr>
</table>

In English and Russian, on a computer and on a phone, where it installs as an app.

## Features

- **218 games in the catalogue:** Minecraft with every common loader, Rust, Valheim, Palworld, Satisfactory, Project Zomboid, TeamSpeak and more, from 267 built-in eggs. Any other Pterodactyl or Pelican egg can be [imported](docs/domains/games.md).
- **Mods and plugins without the manual work:** [modpacks](docs/domains/modpacks.md) from Modrinth, CurseForge, FTB and Technic, plugins from Modrinth, and [uMod plugins for Rust](docs/domains/rust-plugins.md) with their settings and permissions. A mod that crashes the server at start is switched off by itself, unless other mods or the world need it.
- **Backups you can trust:** encrypted, in restic's format, to S3, Google Drive, Dropbox, OneDrive, Yandex Disk or a local disk. Demand [restores them on trial](docs/domains/storage.md) about once a week, and [`demand-restore`](docs/domains/restore.md) brings them back even without Demand.
- **Several worlds on one server:** [switch saves](docs/domains/saves.md) in seconds, import a world as a ZIP, or install a map from CurseForge.
- **Friends with the rights you give them:** [invite by link](docs/domains/identity.md), from a player who may only press Start to a co-owner.
- **A launcher for your players:** they press Play in [Relic](https://github.com/redstone-md/relic), and the game, its mods and Java [are installed for them](docs/domains/launcher.md).
- **It tells you:** live CPU, memory, disk and network load in the panel; crashes, failed backups and credits that run out [in Telegram or Discord](docs/domains/notifications.md).
- **AI agents can run it:** nearly every action of the panel is in the [API and MCP](docs/api.md), with sign-in by OAuth.

## One address, any machine

<img src="docs/assets/network-en.webp" alt="Players from three countries use one address; the bridge of each player's country takes them to the machine the world is on now" width="100%">

- **Your machines are one pool.** A server [moves with its world](docs/domains/moves.md) to where there is room, and a spare copy takes over when a machine is off. Linux with Docker or Podman, x86-64 or ARM.
- **[Bridges](docs/domains/bridges.md)** give a home server a public address without port forwarding. A server can have up to five, and [one domain name](docs/domains/domains.md) can lead each player to the bridge of their country.
- **Clouds:** AWS and Google Cloud, on your own account and credits.
- **Extra ports** for voice chat mods, Geyser or a web map go through bridges too.

## Quick start

On a Linux machine that stays on (a small VPS, a home server, a NAS):

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh | sudo sh
```

It asks two questions, checks the machine, installs what is missing and prints
a link. The link opens a setup wizard that shows how Demand works and helps
with your account, your machines, backups and the first server. A domain name
is optional. Running the command again updates Demand.

Docker Compose by hand, Unraid, unattended installs, PostgreSQL and releases:
[docs/deployment.md](docs/deployment.md).

### From source

Prerequisites: Rust 1.88+, Node.js 22.

```bash
git clone https://github.com/redstone-md/demand.git
cd demand/crates/control
npm install
npm run ui
npm run dev
```

Then open http://localhost:3000. Details: [docs/getting-started.md](docs/getting-started.md).

## Status

The current version is 0.2.9. Until 1.0 a minor version may change
settings or the API. Spot machines on AWS and everything
on Google Cloud have not been tried on a real account yet. More clouds, SFTP
storage and a hosted version are on the [roadmap](docs/roadmap.md). Changes are
in the [changelog](CHANGELOG.md).

## Project structure

```
crates/
├── control/    # volt.rs app: React UI and Rust domains
├── agent/      # demand-agent: enrols a machine and keeps it connected
├── backup-core/ # backup repositories, shared by the agent and demand-restore
├── eggs/       # Pterodactyl and Pelican eggs parsed into one model
├── oauth-clients/ # OAuth clients built into Demand, shared by control and demand-restore
├── edge/       # (planned) stable address, wake on join, TCP/UDP relay
├── protocol/   # gRPC schema between the agent and the gateway
├── providers/  # cloud adapters: AWS EC2, Google Compute Engine; storage adapters next
├── restore/    # demand-restore: restores backups without Demand
└── saas/       # (planned) billing and marketplace, hosted edition only
site/           # the website
```

## Documentation

- [Getting started](docs/getting-started.md)
- [Configuration](docs/configuration.md)
- [Architecture](docs/architecture.md)
- [Editions](docs/editions.md)
- [Deployment](docs/deployment.md)
- [API and MCP](docs/api.md)
- [Roadmap](docs/roadmap.md)
- [Domains](docs/README.md)
- [Decisions (ADR)](docs/adr/)
- [Changelog](CHANGELOG.md)

## Contributing

1. Create a branch: `feature/short-description` ([Conventional Branch](https://conventional-branch.github.io/)).
2. Commit with [Conventional Commits](https://www.conventionalcommits.org/): `feat(agent): add a2s player query`.
3. Run `cargo fmt --all --check`, `cargo clippy --workspace -- -D warnings` and `npm run typecheck` in `crates/control`.
4. Update `docs/`, `CHANGELOG.md` and both READMEs when behaviour changes.
5. Open a pull request into `main`.

## License

[AGPL-3.0](LICENSE): use, change and share Demand freely; whoever offers a modified
version to others, over a network too, gives them its source. Exceptions and parts
under other licences: [NOTICE.md](NOTICE.md).
