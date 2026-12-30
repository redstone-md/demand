# Configuration

The control plane reads environment variables. In development, copy
`crates/control/.env.example` to `crates/control/.env.local`; `volt dev` and
`volt start` load it.

| Variable | Default | Description |
|---|---|---|
| `PORT` | `3000` | Port of the web UI |
| `APP_URL` | `http://localhost:3000` | Public origin, used in OAuth callbacks, email links and invite links; set it to the address people open, or invite links will not work |
| `DATABASE_URL` | SQLite file at `data/app.db` | `sqlite://…`, `postgres://…` or `mysql://…`; the matching cargo feature must be compiled in |
| `REDIS_URL` | unset | Sessions and rate limits in Redis; needs the `redis` feature |
| `VOLT_SECRET` | unset | 32+ random bytes that encrypt the session cookie; required by `volt start` |
| `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` | unset | GitHub sign-in; callback `$APP_URL/auth/github/callback` |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | unset | Google sign-in; callback `$APP_URL/auth/google/callback` |
| `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET` | unset | Discord sign-in; callback `$APP_URL/auth/discord/callback` |
| `SMTP_URL` | unset | Outgoing email, e.g. `smtps://user:password@smtp.example.com:465`; without it emails go to the log, and team invites are only shown as a link to copy |
| `MAIL_FROM` | `Demand <no-reply@localhost>` | Sender of outgoing email |
| `TRUST_PROXY` | unset | `1` to read client addresses from `X-Forwarded-For` for rate limits |
| `GATEWAY_PORT` | `8443` | Port of the agent gateway (gRPC over TLS) |
| `BRIDGE_TUNNEL_PORT` | `8444` | Port bridges open for links from game machines; see [domains/bridges.md](domains/bridges.md) |
| `GATEWAY_URL` | `https://<APP_URL host>:<GATEWAY_PORT>` | How agents reach the gateway; printed in the join command |
| `MASTER_KEY` | unset | 32 bytes, base64, that seal cloud account secrets, storage secrets, notification channels and repository passwords; overrides the key file |
| `MASTER_KEY_FILE` | `data/master.key` | Master key file, created with mode 0600 on first start when `MASTER_KEY` is unset |
| `GAME_ART` | on | `off` stops the panel from fetching game icons, covers and banners from Steam; pages then draw their own. See [games](domains/games.md#artwork) |
| `PLAYER_HEADS` | on | `off` stops the panel from asking Mojang for the skins of Minecraft players; every head is then drawn, and launcher players without a skin get one of the game's own. See [servers](domains/servers.md#players) |
| `ART_CACHE_DIR` | `data/art-cache` | Where fetched artwork and player heads are kept, about 20 MB with every known game. Safe to delete |
| `LAUNCHER_DIR` | `data/launcher` | What players of the [launcher](domains/launcher.md) load from the panel: lists of files, packs' configuration, uploaded mods. Gathered again when deleted |
| `PACKS_DIR` | `data/packs` | [Modpacks people uploaded](domains/modpacks.md#your-own-mrpack). Keep it with the database: a server made from one needs its file when it moves to another machine |
| `CURSEFORGE_API_KEY` | unset | Your own CurseForge API key for modpacks and maps; empty means the one an admin entered in the panel, else the one built into official images. It contains `$`: see [CurseForge](domains/modpacks.md#the-curseforge-key) |
| `CURSEFORGE_API_URL` | `https://api.curseforge.com` | A fake of CurseForge's API, for testing |
| `AGENT_DOWNLOAD_URL` | `$APP_URL/downloads/demand-agent-linux-{arch}` | Where cloud machines download the agent; `{arch}` becomes `amd64` or `arm64`. Put the binaries in `crates/control/public/downloads/` to serve them from the console |
| `AWS_ENDPOINT_URL_EC2` | unset | EC2 endpoint for testing, such as LocalStack's `http://localhost:4566` |
| `GCP_ENDPOINT_URL` | unset | A fake of Google's token and Compute Engine endpoints, for testing |
| `GDRIVE_CLIENT_ID`, `GDRIVE_CLIENT_SECRET` | unset | Your own Google "Web application" client, redirect `$APP_URL/storage/oauth/gdrive/callback`. Unset: Demand's built-in desktop client, and the owner pastes the redirected address back. See [storage](domains/storage.md#google-drive-without-setup) |
| `DROPBOX_CLIENT_ID`, `DROPBOX_CLIENT_SECRET` | unset | Dropbox backups; redirect `$APP_URL/storage/oauth/dropbox/callback` |
| `ONEDRIVE_CLIENT_ID`, `ONEDRIVE_CLIENT_SECRET` | unset | OneDrive backups; redirect `$APP_URL/storage/oauth/onedrive/callback` |
| `YANDEX_DISK_CLIENT_ID`, `YANDEX_DISK_CLIENT_SECRET` | unset | Yandex Disk backups; redirect `$APP_URL/storage/oauth/yandex-disk/callback` |
| `DEMAND_STORAGE_BUCKET` | unset | Bucket of the managed "Demand storage"; with the keys and role below, every account gets it. See [storage](domains/storage.md#demand-storage) |
| `DEMAND_STORAGE_ACCESS_KEY_ID`, `DEMAND_STORAGE_SECRET_ACCESS_KEY` | unset | Operator keys that may assume the role below; they never leave control |
| `DEMAND_STORAGE_ROLE_ARN` | unset | Role control assumes through STS for each account's one-hour keys; required, or Demand storage is off. See [keys per account](domains/storage.md#keys-per-account) |
| `DEMAND_STORAGE_ENDPOINT` | unset | S3 endpoint of that bucket; empty for Amazon S3 |
| `DEMAND_STORAGE_REGION` | unset | Region of that bucket; empty means `us-east-1` |
| `DEMAND_STORAGE_QUOTA_GB` | `5` | Space per account in Demand storage, in GiB |

### Container images

The images in `deploy/docker/` change some defaults and add a few variables;
`deploy/.env.example` lists them all.

| Variable | Image default | Description |
|---|---|---|
| `PORT` | `8080` | Web UI |
| `DATABASE_URL` | `sqlite:///data/app.db?mode=rwc` | SQLite in the `/data` volume |
| `MASTER_KEY_FILE` | `/data/master.key` | Master key in the `/data` volume |
| `ART_CACHE_DIR` | `/data/art-cache` | Game artwork in the `/data` volume |
| `LAUNCHER_DIR` | `/data/launcher` | Files for players' launchers in the `/data` volume |
| `PACKS_DIR` | `/data/packs` | Uploaded modpacks in the `/data` volume |
| `PUID`, `PGID` | `1000` | Owner of `/data`; the control plane runs as this user |
| `AGENT_DOWNLOAD_URL` | the image's release on GitHub | `https://github.com/redstone-md/demand/releases/download/vX.Y.Z/demand-agent-linux-{arch}`; `latest/download` in images built locally |
| `DEMAND_GATEWAY`, `DEMAND_JOIN_TOKEN` | unset | Agent image: enrol on the first start |

### Agent

`demand-agent` takes flags or environment variables:

| Variable | Flag | Default | Description |
|---|---|---|---|
| `DEMAND_AGENT_STATE` | `--state-dir` | `/var/lib/demand-agent` | Enrolment, key, certificate and the gateway's CA |
| `DEMAND_AGENT_DATA` | `run --data-dir` | `/var/lib/demand-agent` | Game data; must exist. Its disk is the one reported. Snapshot cache in `cache/` |
| `DEMAND_AGENT_ENGINE` | `run --engine` | none | `docker` or `podman`, for a machine with both; without it [Docker comes first](domains/compute.md#container-runtimes) |

## Cargo features

Database and cache drivers are features of `crates/control`. The default is
`sqlite` and `memory`; add `postgres`, `mysql` or `redis` to switch
with only a URL:

```bash
cargo build --release -p demand-control --features postgres,redis
```

`crates/control/compose.yaml` starts local PostgreSQL, MySQL and
Redis for development: `docker compose up -d postgres redis`.
