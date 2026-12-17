# Deployment and distribution

Status: planned. Nothing is published yet.

## Artifacts

| Artifact | Contents | Platforms |
|---|---|---|
| `demand` binary | control plane, gateway, edge | Linux `amd64`, `arm64` (musl) |
| `demand-agent` binary | the agent, on every game machine | Linux `amd64`, `arm64` (musl) |
| `ghcr.io/redstone-md/demand` image | the binary, UI assets, SQLite in `/data` | `linux/amd64`, `linux/arm64` |

## One-click installs

| Platform | Channel | Format |
|---|---|---|
| Unraid | Community Applications | XML template |
| TrueNAS SCALE 24.10+ | `truenas/apps` catalog | Docker Compose app |
| CasaOS, ZimaOS | App Store | Compose file with `x-casaos` metadata |
| Umbrel | `umbrel-apps` | Compose file and `umbrel-app.yml` |
| Synology, Portainer, plain Docker | `docker-compose.yml` in this repository | Compose |
| Proxmox VE | community-scripts | LXC with the native binary, no Docker |
| Any Linux | install script | binary and a systemd unit |

On Docker-based platforms the agent runs games as sibling containers through
the host's Docker socket. Access to `/var/run/docker.sock` is equal to root on
the host; every template marks the mount and the docs say so.

## Container conventions

Every template uses the same contract:

| Item | Value |
|---|---|
| Data volume | `/data` (database, keys, local game data) |
| Web UI | port `8080` |
| Agent gateway | port `8443` |
| Edge | `25565/tcp`, `19132/udp`, and a range such as `27000-27100/tcp+udp` |
| User | `PUID`, `PGID` environment variables |
| Health | `GET /healthz` |
| Config | environment variables only; full list in `configuration.md` once code exists |

## CI

Two GitHub Actions workflows, no more:

| Workflow | Runs on | Does |
|---|---|---|
| `ci.yml` | pull requests and `main` | format, lint, tests, the resource-budget test |
| `release.yml` | version tags | builds binaries and the multi-arch image, publishes them, updates the platform templates |
