# Deployment

There are three ways to run Demand yourself:

1. [Install the panel](#install-the-panel) with one command on a Linux host
   with a domain: Docker Compose, Caddy and HTTPS.
2. [Install an agent](#install-an-agent) with one command on each machine that
   runs game servers.
3. [Docker Compose by hand](#docker-compose), for a host without a domain, a
   NAS or your own reverse proxy. [Unraid](#unraid) has templates.

Every release publishes these artifacts ([Releasing](#releasing)):

| Artifact | Where | Contents |
|---|---|---|
| `ghcr.io/redstone-md/demand` | GitHub Container Registry, `linux/amd64` and `linux/arm64` | control plane and gateway, built UI, SQLite and PostgreSQL drivers, Debian slim |
| `ghcr.io/redstone-md/demand-agent` | same | static `demand-agent` on Alpine |
| `demand-agent-linux-amd64`, `demand-agent-linux-arm64` | GitHub Releases | static musl binaries |
| `SHA256SUMS` | GitHub Releases | checksums of the binaries |

Image tags are `X.Y.Z`, `X.Y` and `latest`. The control plane and an agent
each stay under 1 vCPU and 1 GB of memory.

## Install the panel

On a Linux host whose domain already points at it, with ports 80, 443 and
8443 open:

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh \
  | sudo sh -s -- --domain demand.example.com
```

[`deploy/install/panel.sh`](../deploy/install/panel.sh) downloads the Compose
files to `/opt/demand`, writes `.env` with a new `VOLT_SECRET`,
`APP_URL=https://<domain>` and `COMPOSE_FILE=compose.yaml:compose.caddy.yaml`,
and runs `docker compose up -d`. Caddy gets a Let's Encrypt certificate for
the domain and forwards to the web UI; the agent gateway on 8443 uses mutual
TLS with Demand's own authority, so it is published directly, not through
Caddy. Open `https://<domain>`: the first account is the admin.

| Option | Effect |
|---|---|
| `--install-docker` | installs Docker with get.docker.com when it is missing; without it the script stops and says how |
| `--postgres` | adds `compose.postgres.yaml` and a generated `POSTGRES_PASSWORD` |
| `--with-agent` | also installs `demand-agent` on this host, not yet enrolled; see [Panel and bridge on one host](#panel-and-bridge-on-one-host) |
| `--dir PATH` | another folder than `/opt/demand` |
| `--version vX.Y.Z` | runs that release instead of `latest` and pins it in `.env` (see [Upgrading](#upgrading)); needed for a pre-release such as `v0.1.0-rc.2`, which moves neither `latest` nor GitHub's latest release. `agent.sh` takes the same flag |
| `--ref REF` | Compose files from another branch or tag than `main` |

Running it again keeps the secrets, refreshes the Compose files and pulls
the images. Later `docker compose` commands run in `/opt/demand` without
`-f`, because `.env` sets `COMPOSE_FILE`.

## Install an agent

In the console open Machines → Add machine. The page shows a one-line
command; run it as root on the machine:

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/agent.sh \
  | sh -s -- --join https://demand.example.com:8443 dmd1_...
```

[`deploy/install/agent.sh`](../deploy/install/agent.sh) needs Linux on x86_64
or aarch64 with systemd and Docker. It:

1. checks Docker, or installs it with `--install-docker`;
2. downloads `demand-agent-linux-<arch>` from the latest release and checks it
   against `SHA256SUMS`;
3. installs it to `/usr/local/bin/demand-agent`;
4. runs `demand-agent join`, which saves the enrolment in
   `/var/lib/demand-agent`;
5. writes `/etc/systemd/system/demand-agent.service` (`Restart=always`, state
   and game data in `/var/lib/demand-agent`) and starts it.

The agent runs as root: it hands game folders to the game containers' user
with `chown`, and the Docker socket it drives is root-equivalent, so a
separate user in the `docker` group would gain no isolation.

Running the script again upgrades the binary and restarts the service; an
enrolled machine ignores `--join`. Other options: `--version vX.Y.Z` pins a
release, `--no-join` installs without enrolling, `--uninstall` removes the
service and the binary, and `--uninstall --purge` also deletes
`/var/lib/demand-agent`. Without systemd the script stops after the join and
prints the command to start.

The agent dials out to the gateway, so the machine needs no open ports. To run
it in a container instead, see [The agent's data directory](#the-agents-data-directory).

## Docker Compose

```bash
git clone https://github.com/redstone-md/demand.git
cd demand/deploy
cp .env.example .env
openssl rand -base64 48          # paste into VOLT_SECRET
docker compose up -d
```

Open `APP_URL` (default http://localhost:8080). The first account is the
admin. `.env.example` lists every variable with its default. `docker compose
build` builds the images from the checkout instead of pulling them.

- **HTTPS with Caddy:** set `DEMAND_DOMAIN` and
  `COMPOSE_FILE=compose.yaml:compose.caddy.yaml` in `.env`. Caddy publishes
  80 and 443, `APP_URL` becomes `https://$DEMAND_DOMAIN` and the web port is
  no longer published. Behind your own proxy, forward to port 8080, keep 8443
  direct and set `TRUST_PROXY=1`.
- **PostgreSQL:** set `POSTGRES_PASSWORD` (`openssl rand -hex 24`) and add
  `compose.postgres.yaml` to `COMPOSE_FILE`. The override starts PostgreSQL
  and points `DATABASE_URL` at it; without the password Compose stops with a
  hint.
- **Agent on the same host:** in the console open Machines → Add machine,
  copy the token into `DEMAND_JOIN_TOKEN`, add `agent` to
  `COMPOSE_PROFILES` and run `docker compose up -d`. The agent enrols on its
  first start; later starts ignore the token. It dials `https://control:8443`
  inside the Compose network.
- **Agents on other machines** dial `GATEWAY_URL`, which defaults to the
  `APP_URL` host on port 8443. Set it when the published gateway port differs
  or agents reach the server under another name.
- **Cloud machines** download the agent from `AGENT_DOWNLOAD_URL`; the image
  defaults it to the binaries of its own release.

### Container contract

| Item | Value |
|---|---|
| Data volume | `/data`: `app.db` (SQLite) and `master.key` |
| Web UI | port `8080` |
| Agent gateway | port `8443` |
| User | `PUID`, `PGID` (default `1000`); the entrypoint hands `/data` to them and drops root |
| Config | environment variables, listed in [configuration.md](configuration.md) |
| Required | `VOLT_SECRET`; the container exits with a hint when it is missing |

The control image runs `npm run ui` during the build, which downloads the
React Bits components; their licence allows shipping them compiled, not as
source. `--build-arg FEATURES=` builds without PostgreSQL;
`FEATURES=postgres,mysql,redis` adds drivers.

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
on the host, and the agent image runs as root for the same reasons as the
service above. CPU, memory and disk are the host's, but the machine page
shows the container's OS (Alpine) and no busy programs, because the agent sees
only its own processes.

### Panel and bridge on one host

A small VPS can run the panel and be the bridge for servers that run on cloud
VMs ([lifecycle.md](domains/lifecycle.md#on-demand)). The Compose `agent`
profile cannot be the bridge: its container publishes no bridge ports. Run the
agent on the host instead: `panel.sh --with-agent` installs it, and after
sign-up you enrol it with the command from Machines → Add machine, dialling
the gateway by the panel's public name:

```bash
sh /opt/demand/agent.sh --join https://demand.example.com:8443 dmd1_...
```

The same works with the container, `--network host` and
`DEMAND_GATEWAY=https://demand.example.com:8443`. Through `127.0.0.1` the
gateway would see the agent at Docker's bridge address, such as `172.18.0.1`,
and show that to players as the server's address.

- Keep `APP_URL` and `GATEWAY_URL` on the VPS's public name, so cloud VMs can
  download the agent and dial the gateway.
- Open the bridge's game ports and the link port 8444 in the VPS firewall.
- The gateway sees this agent at the VPS's public address, which servers
  placed here show to players.
- Do not offer this machine to automatic placement unless a server fits next
  to the panel ([compute.md](domains/compute.md#own-machines-for-automatic-placement)).

This layout is not verified end to end yet.

## Unraid

`deploy/unraid/demand.xml` (control plane) and
`deploy/unraid/demand-agent.xml` (agent) are Community Applications templates.
Until they are listed, copy them to
`/boot/config/plugins/dockerMan/templates-user/` on the server, then in
Docker → Add Container pick *Demand* and *Demand-Agent*.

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
cd /opt/demand           # or deploy/ in a checkout
docker compose pull
docker compose up -d
```

An install made with `panel.sh --version vX.Y.Z` is pinned to that release
in `.env` (`DEMAND_IMAGE`, `DEMAND_AGENT_IMAGE`): upgrade it by running
`panel.sh` again with the new `--version`, or without one to follow `latest`.
`panel.sh` sets both variables on every run, so set your own images after it.

Migrations run on start. Agents installed with the script upgrade by running
it again; agent containers with `docker pull` and a restart. On Unraid, use
*Check for Updates* and *Apply Update*. Back up `/data` before upgrading.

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

## Releasing

1. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD`
   and start a new empty `## [Unreleased]` above it. Set `version` in the
   crates' `Cargo.toml` to `X.Y.Z`. Merge this into `main`.
2. Tag the merge commit and push the tag:

   ```bash
   git tag -a vX.Y.Z -m vX.Y.Z
   git push origin vX.Y.Z
   ```

   Or, without a terminal: Releases → Draft a new release, a new tag `vX.Y.Z`
   on `main`, Publish. CI fills that release in with the notes and files.

`ci.yml` runs the usual checks on the tag, then:

- `build`, once per architecture on native `amd64` and `arm64` runners:
  builds the static agent binary from `Dockerfile.agent` and pushes both
  images by digest;
- `release`: takes the notes from the `## [X.Y.Z]` section of `CHANGELOG.md`
  and fails when it is missing, tags the images `X.Y.Z`, `X.Y` and `latest`,
  and creates the GitHub Release with the binaries and `SHA256SUMS`, or fills
  in the one made in the web UI.

A tag with a suffix, such as `v1.2.0-rc.1`, makes a pre-release and pushes
only its own image tag. Pull requests and `main` run only the checks.

## Planned

| Platform | Channel | Format |
|---|---|---|
| TrueNAS SCALE 24.10+ | `truenas/apps` catalog | Docker Compose app |
| CasaOS, ZimaOS | App Store | Compose file with `x-casaos` metadata |
| Umbrel | `umbrel-apps` | Compose file and `umbrel-app.yml` |
| Proxmox VE | community-scripts | LXC with the native binary, no Docker |
