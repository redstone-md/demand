# Deployment and distribution

Self-hosted packaging lives in [`deploy/`](../deploy): two Dockerfiles, a
Compose file and Unraid templates. The images are not published yet:
`ghcr.io/redstone-md/demand` and `ghcr.io/redstone-md/demand-agent` are the
names the files use, and until they exist you build them from a checkout.

## Images

| Image | Dockerfile | Contents |
|---|---|---|
| `ghcr.io/redstone-md/demand` | `deploy/docker/Dockerfile.control` | control plane and gateway, built UI, SQLite and PostgreSQL drivers, Debian slim |
| `ghcr.io/redstone-md/demand-agent` | `deploy/docker/Dockerfile.agent` | static `demand-agent` on Alpine |

Build both from the repository root:

```bash
docker build -f deploy/docker/Dockerfile.control -t ghcr.io/redstone-md/demand .
docker build -f deploy/docker/Dockerfile.agent -t ghcr.io/redstone-md/demand-agent .
```

or `docker compose build` in `deploy/`. The control image runs `npm run ui`
during the build, which downloads the React Bits components; their licence
allows shipping them compiled, not as source. `--build-arg FEATURES=` builds
the control plane without PostgreSQL; `FEATURES=postgres,mysql,redis` adds
drivers.

## Container contract

| Item | Value |
|---|---|
| Data volume | `/data`: `app.db` (SQLite) and `master.key` |
| Web UI | port `8080` |
| Agent gateway | port `8443` |
| User | `PUID`, `PGID` (default `1000`); the entrypoint hands `/data` to them and drops root |
| Config | environment variables, listed in [configuration.md](configuration.md) |
| Required | `VOLT_SECRET`; the container exits with a hint when it is missing |

## Docker Compose

```bash
cd deploy
cp .env.example .env
openssl rand -base64 48          # paste into VOLT_SECRET
docker compose up -d
```

Open `APP_URL` (default http://localhost:8080). The first account is the
admin. `.env.example` lists every variable with its default.

- **PostgreSQL:** set `POSTGRES_PASSWORD` (`openssl rand -hex 24`) and add
  `-f compose.yaml -f compose.postgres.yaml` to every `docker compose`
  command. The override starts PostgreSQL and points `DATABASE_URL` at it;
  without the password Compose stops with a hint.
- **Agent on the same host:** in the console open Machines → Add machine,
  copy the token into `DEMAND_JOIN_TOKEN`, add `agent` to
  `COMPOSE_PROFILES` (for example `COMPOSE_PROFILES=agent`) and run
  `docker compose up -d`. The agent enrols on its first start; later starts
  ignore the token. It dials `https://control:8443` inside the Compose
  network.
- **Agents on other machines** dial `GATEWAY_URL`, which defaults to the
  `APP_URL` host on port 8443. Set it when the published gateway port differs
  or agents reach the server under another name.

### The agent's data directory

The agent starts game servers as sibling containers through
`/var/run/docker.sock`. The host daemon bind-mounts each server's folder into
its game container by path, so that path must mean the same folder on the host
and inside the agent container. Mount the agent's directory at the same path
on both sides, and point `DEMAND_AGENT_STATE` and `DEMAND_AGENT_DATA` at it:

```bash
docker run -d --name demand-agent --restart unless-stopped --hostname my-nas \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v /var/lib/demand-agent:/var/lib/demand-agent \
  -e DEMAND_GATEWAY=https://192.168.1.10:8443 -e DEMAND_JOIN_TOKEN=dmd1_... \
  ghcr.io/redstone-md/demand-agent
```

Compose does this with `DEMAND_AGENT_DIR`. The container's hostname becomes
the machine name in the console. Access to the Docker socket is equal to root
on the host. CPU, memory and disk are the host's, but the machine page shows
the container's OS (Alpine) and no busy programs, because the agent sees only
its own processes.

### Panel and bridge on one host

A small VPS can run the panel and be the bridge for servers that run on cloud
VMs ([lifecycle.md](domains/lifecycle.md#on-demand)). The Compose `agent`
profile cannot be the bridge: its container publishes no bridge ports. Run the
agent with the host's network instead, next to the Compose stack:

```bash
docker run -d --name demand-agent --restart unless-stopped --network host \
  --hostname bridge -v /var/run/docker.sock:/var/run/docker.sock \
  -v /var/lib/demand-agent:/var/lib/demand-agent \
  -e DEMAND_GATEWAY=https://127.0.0.1:8443 -e DEMAND_JOIN_TOKEN=dmd1_... \
  ghcr.io/redstone-md/demand-agent
```

- Set `APP_URL` and `GATEWAY_URL` to the VPS's public name, so cloud VMs can
  download the agent and dial the gateway.
- Open the bridge's game ports and the link port 8444 in the VPS firewall.
- The gateway sees this agent at `127.0.0.1`: type the VPS's public address in
  each server's Bridge form.
- Do not offer this machine to automatic placement unless a server fits next
  to the panel ([compute.md](domains/compute.md#own-machines-for-automatic-placement)).

This layout is not verified end to end yet.

## Unraid

`deploy/unraid/demand.xml` (control plane) and
`deploy/unraid/demand-agent.xml` (agent) are Community Applications templates.
Until they are listed, copy them to
`/boot/config/plugins/dockerMan/templates-user/` on the server, then in
Docker → Add Container pick *Demand* and *Demand-Agent*. Both need the images
above, built and pushed to a registry the server can pull from.

1. Install *Demand*: set `VOLT_SECRET` (`openssl rand -base64 48`) and
   `APP_URL` (`http://<server IP>:8080`). Data goes to
   `/mnt/user/appdata/demand`, owned by `PUID` 99 and `PGID` 100.
2. In the console, Machines → Add machine shows the gateway address and a
   token.
3. Install *Demand-Agent* with them in `DEMAND_GATEWAY` and
   `DEMAND_JOIN_TOKEN`. Its folder, `/mnt/user/appdata/demand-agent`, has the
   same path in the container; change the host path, the container path and
   both `DEMAND_AGENT_*` variables together.

## Upgrading

```bash
cd deploy
docker compose pull      # or: git pull && docker compose build
docker compose up -d
```

Migrations run on start. On Unraid, use *Check for Updates* and *Apply
Update*. Back up `/data` before upgrading.

## Backing up

`/data` holds all state of a SQLite install: the database and the master key
that seals cloud account secrets. Without the key the sealed secrets cannot be
read, so keep both together. Stop the control plane for a consistent copy:

```bash
docker compose stop control
docker run --rm -v demand_demand-data:/data -v "$PWD":/backup alpine \
  tar czf /backup/demand-data.tgz -C /data .
docker compose start control
```

With `DEMAND_DATA` set to a host path, copy that folder instead. With
PostgreSQL, also run `docker compose exec postgres pg_dump -U demand demand`.
The agent's directory holds its enrolment and game data; a lost enrolment is
fixed by adding the machine again.

## Planned

| Artifact | Platforms |
|---|---|
| `demand`, `demand-agent` binaries | Linux `amd64`, `arm64` (musl) |
| Multi-arch images | `linux/amd64`, `linux/arm64` |

| Platform | Channel | Format |
|---|---|---|
| TrueNAS SCALE 24.10+ | `truenas/apps` catalog | Docker Compose app |
| CasaOS, ZimaOS | App Store | Compose file with `x-casaos` metadata |
| Umbrel | `umbrel-apps` | Compose file and `umbrel-app.yml` |
| Proxmox VE | community-scripts | LXC with the native binary, no Docker |
| Any Linux | install script | binary and a systemd unit |

Publishing images and binaries is not automated yet. CI is one workflow,
`ci.yml`, for pull requests and `main`.
