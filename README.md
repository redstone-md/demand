<div align="center">

<img src="docs/assets/banner.svg" alt="Demand" width="100%">

**English** · [Русский](README.ru.md)

[![CI](https://img.shields.io/github/actions/workflow/status/redstone-md/demand/ci.yml?branch=main&label=CI)](https://github.com/redstone-md/demand/actions)

Demand runs game and voice servers only while people play. A server sleeps as
an encrypted snapshot in your own storage, wakes when a friend connects, and
shuts down when nobody is online, so free cloud credits or a small VPS last
for months of evenings with friends. Run it yourself on any Linux box or NAS,
or use the hosted version.

</div>

## Table of contents

- [Features](#features)
- [Status](#status)
- [Quick start](#quick-start)
- [Project structure](#project-structure)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## Features

- **Any game from an egg:** 256 are built in (Minecraft vanilla and modded, SteamCMD games, TeamSpeak, Mumble), and any other Pterodactyl or Pelican egg can be imported.
- **Pay only for play time:** the server sleeps after the last player leaves, or backs up to your drive and deletes its cloud VM; the next player who connects creates a VM, restores the backup and plays.
- **Wake on join:** Minecraft players see "Sleeping — join to start"; when they connect the server starts, and they wait on a small island that takes them there by itself.
- **Bridges:** an always-on machine such as an Oracle Always Free VM gives a server a stable public address, relays to a home machine over a few multiplexed mTLS links with PROXY protocol v2, and wakes the server when a player connects.
- **Your clouds and your machines:** GCP, Azure, AWS, Yandex Cloud, Hetzner and others with your own credits, or a home PC, NAS or VPS; your own machines are used first, for free.
- **Your machines are one pool:** a server runs wherever there is room and takes its world along, from the panel's own host to a laptop; friends keep one address, and a spare copy takes over when a machine is off.
- **Plugins and mods from Modrinth:** search, install with dependencies, update, turn off and remove them from the server's page; each download is checked against its hash.
- **A launcher for your players:** they press Play in [Relic](https://github.com/redstone-md/relic) and are on the server, with the game, its mods and Java installed for them; accounts by invite code, and nobody joins under another name.
- **Several worlds on one server:** switch between saves in seconds, import a world as a ZIP, or install a Minecraft map from CurseForge.
- **Backups where you want them:** encrypted restic-compatible snapshots after each stop and on demand, to S3, R2, B2, MinIO, a local disk, Google Drive, Dropbox, OneDrive, Yandex Disk or the included Demand storage; SFTP comes next.
- **Backups that are checked:** about once a week Demand restores the newest backup on trial while the server sleeps, compares every file and shows the result; starting the server always goes first.
- **Restore without Demand:** `demand-restore` brings a server's backups back from its recovery kit and your storage, even if the Demand instance or its host is gone.
- **Told when something happens:** Telegram or Discord messages when a server crashes, a backup fails, a machine goes offline, a disk fills up or cloud credits run out.
- **Team access by invite:** invite friends by link to sign up, with presets from Player to Owner or chosen permissions per server; the account that invited you cannot be removed by you.
- **Your own domain, optional:** connect a Cloudflare zone, then give each server a name in its settings, such as `smp.example.com`, with an SRV record for Minecraft Java, kept current when its machine's IP changes.
- **Several games, one machine:** keep all worlds, run one at a time, swap to another game when the current one is idle.
- **Small footprint:** no Docker on dedicated machines; the agent targets 15 MB of RAM, so a 1 vCPU / 1 GB VM is enough.
- **Set up in minutes:** one command and a wizard in the browser that needs no server experience; also Unraid, TrueNAS, CasaOS, Umbrel, Proxmox and Docker Compose.

## Status

Early development. The control plane runs accounts, the game catalogue and
server settings; machines enrol with `demand-agent` and run games in Docker,
and AWS and Google Cloud machines are created from the console, sleep or are deleted after a
backup when idle, and are created again when a player connects. Snapshots go to S3-compatible storage or a local disk and restore
from the server's page. The edge comes next, following the
[roadmap](docs/roadmap.md). The architecture is in [docs/](docs/).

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

Not chosen yet; see [ADR 0007](docs/adr/0007-open-core.md).
