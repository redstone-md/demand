<div align="center">

<img src="docs/assets/banner.svg" alt="Demand" width="100%">

**English** · [Русский](README.ru.md)

Demand runs game and voice servers only while people play. A server sleeps as
an encrypted snapshot in your own storage, wakes when a friend connects, and
shuts down when nobody is online, so free cloud credits or a small VPS last
for months of evenings with friends. Run it yourself on any Linux box or NAS,
or use the hosted version.

</div>

## Table of contents

- [Features](#features)
- [Status](#status)
- [Project structure](#project-structure)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## Features

- **Any game from an egg:** Minecraft vanilla and modded, SteamCMD games, TeamSpeak and Mumble, from Pterodactyl and Pelican eggs without changes.
- **Pay only for play time:** the server sleeps after the last player leaves and in cold mode its cloud VM is deleted until the next session.
- **Wake on join:** Minecraft players see "Sleeping — join to start" and the server starts when they connect.
- **Your clouds and your machines:** GCP, Azure, AWS, Yandex Cloud, Hetzner and others with your own credits, or a home PC, NAS or VPS.
- **Backups where you want them:** restic-compatible snapshots to S3, R2, B2, Google Drive, Dropbox, OneDrive or SFTP.
- **Several games, one machine:** keep all worlds, run one at a time, swap to another game when the current one is idle.
- **Small footprint:** no Docker on dedicated machines; the agent targets 15 MB of RAM, so a 1 vCPU / 1 GB VM is enough.
- **One-click install:** Unraid, TrueNAS, CasaOS, Umbrel, Proxmox and Docker Compose.

## Status

Design stage. The architecture is in [docs/](docs/); the code comes next,
following the [roadmap](docs/roadmap.md).

## Project structure

```
crates/
├── control/    # volt.rs app: React UI and Rust domains
├── agent/      # runs eggs on game machines, players, snapshots
├── edge/       # stable address, wake on join, TCP/UDP relay
├── protocol/   # messages between control, agent and edge
├── providers/  # cloud and storage adapters
└── saas/       # billing and marketplace, hosted edition only
```

## Documentation

- [Architecture](docs/architecture.md)
- [Editions](docs/editions.md)
- [Deployment](docs/deployment.md)
- [Roadmap](docs/roadmap.md)
- [Domains](docs/README.md)
- [Decisions (ADR)](docs/adr/)
- [Changelog](CHANGELOG.md)

## Contributing

1. Create a branch: `feature/short-description` ([Conventional Branch](https://conventional-branch.github.io/)).
2. Commit with [Conventional Commits](https://www.conventionalcommits.org/): `feat(agent): add a2s player query`.
3. Update `docs/`, `CHANGELOG.md` and both READMEs when behaviour changes.
4. Open a pull request into `main`.

## License

Not chosen yet; see [ADR 0007](docs/adr/0007-open-core.md).
