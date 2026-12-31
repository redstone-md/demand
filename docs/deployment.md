# Deployment

There are three ways to run Demand yourself:

1. [Install the panel](#install-the-panel) with one command on a Linux host.
2. [Install an agent](#install-an-agent) with one command on each further
   machine that runs game servers.
3. [Docker Compose by hand](#docker-compose), for macOS, Windows or your own
   reverse proxy. [Unraid](#unraid) has templates.

However you install it, the [first visit](#the-first-visit) opens a wizard.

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

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/panel.sh | sudo sh
```

In a terminal [`panel.sh`](../deploy/install/panel.sh) asks, in English or
Russian, and Enter accepts the answer in brackets:

- the domain that opens the panel, or none: then it opens by the machine's
  address, `http://<address>:8080`;
- whether games run on this machine too (yes).

Before it changes anything it checks the processor, memory, disk, the ports
and where the domain points, and offers to install Docker if it is missing.
Then it writes `/opt/demand/.env` with new secrets, starts the containers,
waits until they are healthy, adds the machine to the panel and prints the
link of the [first visit](#the-first-visit).

With a domain, open ports 80, 443 and 8443. Caddy gets a Let's Encrypt
certificate and forwards to the web UI. Port 8443, where agents connect, uses
mutual TLS with Demand's own authority and bypasses Caddy.

Running the command again updates Demand and keeps every setting and secret;
flags change what they name. Without a terminal, or with `--yes`, it asks
nothing:

```bash
curl -fsSL .../panel.sh | sudo sh -s -- --yes --domain demand.example.com --with-agent
```

| Option | Effect |
|---|---|
| `--domain NAME`, `--lan` | the panel's name, or no name |
| `--with-agent`, `--no-agent` | whether games run here; without a terminal the default is no |
| `--yes` | asks nothing |
| `--lang en`, `--lang ru` | language of the questions |
| `--install-docker` | installs Docker without asking |
| `--postgres` | adds `compose.postgres.yaml` and a generated `POSTGRES_PASSWORD` |
| `--dir PATH` | another folder than `/opt/demand` |
| `--version vX.Y.Z` | runs that release instead of `latest` and pins it in `.env` (see [Upgrading](#upgrading)); needed for a pre-release, which moves neither `latest` nor GitHub's latest release |
| `--no-pull` | uses the images this machine already has |
| `--ref REF` | files from another branch or tag than `main` |

### Games on the panel's machine

The script runs the agent as a container with the host's network and process
list ([`compose.games.yaml`](../deploy/compose.games.yaml)). It joins with a
one-time token that the panel issues to its own command line inside the
container (`demand-setup machine <name>`); the token is not stored. The agent
dials the panel by its domain, or else by the machine's address, because the
address it connects from is the one players get. An agent that `agent.sh`
installed as a service stays one and is updated.

This machine can also be the bridge for servers that run elsewhere
([lifecycle.md](domains/lifecycle.md#on-demand)): open the bridge's game ports
and the link port 8444.

## The first visit

An instance without an account sends every page to `/setup`, which asks for a
code. The link carries it:

| Installed with | The link |
|---|---|
| `panel.sh` | printed at the end; again with `docker compose exec control demand-setup link` in `/opt/demand` |
| Docker Compose by hand, Unraid | in the log of the container, or `docker exec <container> demand-setup link` |

The code makes sure that only the person who installed Demand creates the
first account, which is the admin. It stops working once the account exists.
[setup.md](domains/setup.md) describes the wizard.

## Install an agent

In the console open Machines → Add machine. The page shows a one-line
command; run it on the machine:

```bash
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/agent.sh \
  | sudo sh -s -- --join https://demand.example.com:8443 dmd1_...
```

[`deploy/install/agent.sh`](../deploy/install/agent.sh) needs Linux on x86_64
or aarch64 with systemd. It:

1. downloads `demand-agent-linux-<arch>` from the release of `--version`, or the latest, and checks
   it against `SHA256SUMS`; the command in the panel names the panel's own release;
2. installs it to `/usr/local/bin/demand-agent`;
3. takes the machine's Docker, or else its Podman (3.4 or newer). Where neither is, it asks to install one, or does
   so with `--install-engine`: Podman, or Docker if the system's Podman is too old;
4. runs `demand-agent join`, which saves the enrolment in
   `/var/lib/demand-agent`;
5. writes `/etc/systemd/system/demand-agent.service` (`Restart=always`, state
   and game data in `/var/lib/demand-agent`) and starts it.

The agent runs as root: it hands game folders to the game containers' user
with `chown`, and the Docker or Podman socket it drives is root-equivalent, so a
separate user would gain no isolation.

#### From Docker to Podman

Podman takes some 40 MiB less than Docker, which counts on a machine with 1 GB. Stop the machine's servers in the
console, then run on the machine:

```sh
curl -fsSL https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/agent.sh \
  | sudo sh -s -- --install-podman
```

The script refuses while Docker still runs a game server, and leaves the agent as it was. The servers keep their files
and settings; at the next start their images are downloaded again. When nothing else
runs in Docker, the script prints the command that turns Docker off. `--install-docker` goes back. Later upgrades keep
the choice.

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

`docker compose exec control demand-setup link` prints the link of the
[first visit](#the-first-visit). `.env.example` lists every variable with its default. `docker compose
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
- **Agent on the same host:** add `compose.games.yaml` to `COMPOSE_FILE` and
  `agent` to `COMPOSE_PROFILES`. In the console open Machines → Add machine
  and join once with its address and token:
  `docker compose run --rm agent join <address> <token>`, then
  `docker compose up -d`.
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
service above. CPU, memory and disk are the host's. The machine page shows the
host's system and busy programs only with `--network host --pid host` and
`/etc/os-release` mounted, as `compose.games.yaml` does; otherwise the agent
sees its own container.

## Unraid

`deploy/unraid/demand.xml` (control plane) and
`deploy/unraid/demand-agent.xml` (agent) are Community Applications templates.
Until they are listed, copy them to
`/boot/config/plugins/dockerMan/templates-user/` on the server, then in
Docker → Add Container pick *Demand* and *Demand-Agent*.

1. Install *Demand*: set `VOLT_SECRET` (`openssl rand -base64 48`) and
   `APP_URL` (`http://<server IP>:8080`). Data goes to
   `/mnt/user/appdata/demand`, owned by `PUID` 99 and `PGID` 100. The log of
   the container shows the link of the [first visit](#the-first-visit).
2. In the console, Machines → Add machine shows the gateway address and a
   token.
3. Install *Demand-Agent* with them in `DEMAND_GATEWAY` and
   `DEMAND_JOIN_TOKEN`. Its folder, `/mnt/user/appdata/demand-agent`, has the
   same path in the container; change the host path, the container path and
   both `DEMAND_AGENT_*` variables together.

## Upgrading

Run `panel.sh` again, or:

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
2. Nothing else. Once the checks on `main` pass, the `tag` job of `ci.yml` tags
   that commit `vX.Y.Z` and starts the workflow on the tag. It does nothing while
   the version in `crates/control/Cargo.toml` has a tag already or no section in
   `CHANGELOG.md`.

If the tag is there but its run is not, start it under Actions → CI → Run
workflow with the tag as the ref. A tag pushed by hand, or made with a release in
the web UI, works too; CI fills that release in with the notes and files.

`ci.yml` runs the usual checks on the tag, then:

- `build`, once per architecture on native `amd64` and `arm64` runners:
  builds the static agent binary from `Dockerfile.agent` and pushes both
  images by digest;
- `release`: takes the notes from the `## [X.Y.Z]` section of `CHANGELOG.md`
  and fails when it is missing, tags the images `X.Y.Z`, `X.Y` and `latest`,
  and creates the GitHub Release with the binaries and `SHA256SUMS`, or fills
  in the one made in the web UI.

A tag with a suffix, such as `v1.2.0-rc.1`, makes a pre-release and pushes
only its own image tag. Pull requests run only the checks.

## Planned

| Platform | Channel | Format |
|---|---|---|
| TrueNAS SCALE 24.10+ | `truenas/apps` catalog | Docker Compose app |
| CasaOS, ZimaOS | App Store | Compose file with `x-casaos` metadata |
| Umbrel | `umbrel-apps` | Compose file and `umbrel-app.yml` |
| Proxmox VE | community-scripts | LXC with the native binary, no Docker |
