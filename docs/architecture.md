# Architecture

Demand runs multiplayer game servers only while people play. A server sleeps
as a backup in the owner's storage, wakes when a player connects or someone
presses Start, and goes back to sleep when nobody has played for a while. The
machine it runs on can be a cloud VM paid with the owner's credits, a machine
the owner already has, or capacity rented by the hour through Demand.

Status: partly built. The control plane, the catalogue, server settings, machine
enrolment and the agent gateway exist; the rest of this page is the target.

## Components

```mermaid
flowchart LR
    player([Player]) -->|game TCP/UDP| edge
    user([Owner]) -->|HTTPS| control
    subgraph host[Control host: self-hosted box or SaaS]
        control[Control plane<br/>volt.rs: UI, API, scheduler]
        edge[Edge<br/>stable address, wake, relay]
        gateway[Agent gateway<br/>gRPC over TLS]
        db[(SQLite or PostgreSQL)]
        control --- db
        control --- gateway
        control --- edge
    end
    subgraph node[Game machine: cloud VM, VPS, home PC, NAS]
        agent[demand-agent]
        game[Game container<br/>from an egg]
        agent --> game
    end
    agent -->|outbound connection| gateway
    edge -->|relay| game
    agent -->|snapshots| storage[(Owner's storage<br/>S3, Drive, Dropbox, ...)]
    control -->|create / delete VM| cloud[(Cloud APIs)]
```

| Component | Runs on | Job |
|---|---|---|
| Control plane | the control host | UI, API, accounts, game catalog, scheduler, provider adapters |
| Agent gateway | the control host, same binary | long-lived connections from agents; console and file streams |
| Edge | the control host by default, or its own machine | stable game address, wake on connect, TCP/UDP relay |
| `demand-agent` | every game machine | runs eggs, reports players, saves, snapshots, restores |

The control plane, the gateway and the edge ship as one binary; `demand edge`
will start the edge alone. The agent is a separate binary, `demand-agent`:
it leaves out the web UI and the database drivers, so it stays a few
megabytes on disk and in memory.

## Repository layout

```
crates/
├── control/      # volt.rs app: app/ (React UI) and server/ (Rust domains)
├── agent/        # demand-agent: enrolment, gateway session, Docker and Podman, player counts, snapshots
├── backup-core/  # restic repositories through OpenDAL, shared by the agent and demand-restore
├── eggs/         # egg parsing and placeholders, used by control and agent
├── oauth-clients/ # OAuth clients built into Demand (Google Drive desktop client), shared by control and demand-restore
├── edge/         # TCP/UDP relay and protocol-aware wake
├── protocol/     # gRPC schema (compiled with protox) and the enrolment token
├── providers/    # compute and storage adapters behind shared traits
├── restore/      # demand-restore: restores backups from a recovery kit without Demand
└── saas/         # billing, marketplace, partner payouts (not in self-hosted)
```

Inside `crates/control/server/` code is grouped by domain, each with
`domain/`, `application/`, `infrastructure/` and `presentation/` layers:

| Domain | Page |
|---|---|
| `auth`, `access` | [domains/identity.md](domains/identity.md) |
| `games`, `art` | [domains/games.md](domains/games.md) |
| `servers`, `room`, `plugins`, `crashes` | [domains/servers.md](domains/servers.md) |
| `curseforge` | [domains/modpacks.md](domains/modpacks.md) |
| `saves` | [domains/saves.md](domains/saves.md) |
| `voice` | [domains/voice.md](domains/voice.md) |
| `launcher` | [domains/launcher.md](domains/launcher.md) |
| `lifecycle`, `jobs` | [domains/lifecycle.md](domains/lifecycle.md) |
| `compute` | [domains/compute.md](domains/compute.md) |
| `storage` | [domains/storage.md](domains/storage.md) |
| `networking` | [domains/networking.md](domains/networking.md) |
| `domains` | [domains/domains.md](domains/domains.md) |
| `notifications` | [domains/notifications.md](domains/notifications.md) |
| `billing`, `partners` (SaaS) | [domains/billing.md](domains/billing.md) |

Domains talk to each other only through their public module API. Provider
adapters implement traits from `compute` and `storage`; the domains never
import a cloud SDK directly.

## Framework

The control plane is a [volt.rs](https://github.com/redstone-md/volt.rs) app:
React pages in `app/`, Rust loaders, actions and API routes in `server/`, a
generated TypeScript client, i18n routing for English and Russian. The
scheduler and the reconciler run as `App::task` background tasks.

volt.rs has no WebSocket support. Agents need long-lived two-way streams, so
the agent gateway listens on its own port as a task inside the same process.
The browser console polls an action once a second (see
[Servers](domains/servers.md#console)); file manager actions wait for the
agent's answer (see [Servers](domains/servers.md#files)). See [ADR 0001](adr/0001-use-volt-rs.md).

## Communication

| From → to | Transport | Why |
|---|---|---|
| Agent → gateway | gRPC over TLS, agent dials out | works behind NAT and home routers |
| Browser → control | volt actions, the console polled once a second | live console; file manager requests answered by the agent within 10 s |
| Control → edge | in-process call, or gRPC when the edge runs alone | route table and wake events |
| Agent → edge | QUIC tunnel, agent dials out, only while a server runs | game traffic to machines behind NAT |
| Agent → storage | direct, through OpenDAL | world data never passes through the control host |
| Control → clouds | provider HTTP APIs | create, start, stop and delete VMs |
| Control → Modrinth | HTTPS, API v2, with a User-Agent, the rate limit and an in-memory cache | plugin and mod catalog, identifying jars by hash |
| Control → uMod | HTTPS, with a User-Agent and an in-memory cache | Rust plugins: the catalog, versions and the files, checked against their SHA-1 |
| Control → Steam CDN | HTTPS, only the files listed in `eggs/art.json` | game icons, covers and banners, fetched once and served by the panel; off with `GAME_ART=off` |
| Control → Mojang | HTTPS, only `api.mojang.com`, `sessionserver.mojang.com` and `textures.minecraft.net`, limited and cached on disk | heads of Minecraft players and default skins of launcher players, served by the panel; off with `PLAYER_HEADS=off` |
| Control → Telegram, Discord | HTTPS, only `api.telegram.org` and `discord.com`, no redirects | notifications to owners who connected a channel |
| Control → CurseForge | HTTPS, REST v1 with the instance's own key or the built-in one; answers are not kept, as its terms ask | modpacks and maps |
| Control → Feed The Beast, Technic | HTTPS, without a key | modpacks |
| Launcher and game of a player → control | HTTPS, version 1 of Relic's protocol and Mojang's login interface | accounts, files, proof of who joins |
| Game server → control | HTTPS, Mojang's login interface through authlib-injector | the check of players who join |
| Control → Feed The Beast | HTTPS | the files of FTB packs |
| Agent → file servers of Modrinth, CurseForge, Feed The Beast, GitHub and GitLab | HTTPS, only the hosts in `servers/fetch`; the last two because Modrinth packs may name them | downloads of plugins, mods, modpacks and maps, checked against their SHA-512 or SHA-1 |

Agents enrol with a one-time token. A new cloud VM gets the token and the
agent binary through cloud-init.

## Resource budget

A 1 vCPU / 1 GB machine must leave nearly all of its memory to the game.

| Process | Idle RSS | Idle CPU |
|---|---|---|
| `demand-agent` | ≤ 15 MB | ≈ 0 %, event-driven |
| Edge | ≤ 15 MB | ≈ 0 % with idle connections |
| Control plane, self-hosted, SQLite | ≤ 60 MB | ≈ 0 % |

An end-to-end test on a 1/1 VM measures these numbers and fails the build when
one is exceeded.

How the agent stays inside the budget:

- a single-threaded tokio runtime;
- no container daemon on machines with Podman ([ADR 0010](adr/0010-podman-beside-docker.md));
- logs and metrics stream only while someone watches; otherwise one summary a minute;
- metrics are read from cgroup files on request;
- player queries run every 30–60 s and only while the server is online;
- snapshots run after the game stops, at low priority.

For comparison, measured on 2026-12-17: an idle `dockerd` used 86 MB RSS and
`containerd` 41 MB, with no containers running. Podman's figures are in
[ADR 0010](adr/0010-podman-beside-docker.md).

## Editions

Self-hosted and SaaS build from the same code. SaaS adds the `saas` crate.
See [editions.md](editions.md).
