# Storage

Server data lives in the owner's storage as encrypted, deduplicated
snapshots. The agent writes them directly; data never passes through the
control host.

## Libraries

| Crate | Role |
|---|---|
| [`rustic_core`](https://github.com/rustic-rs/rustic_core) 0.14 | restic-compatible repository: chunking, deduplication, zstd, encryption, `forget` and `prune` |
| [`rustic_backend`](https://github.com/rustic-rs/rustic_core) 0.8 | rustic's backend over OpenDAL, built with only the `opendal` feature |
| [`opendal`](https://github.com/apache/opendal) 0.59 | one API over the storage services below; `rustic_backend` pins this version |
| [`oauth2`](https://crates.io/crates/oauth2) 5 | the control plane's authorization code flow with PKCE and token refresh for cloud drives |

The repository format is restic's, so an owner can restore with the `restic`
or `rustic` CLI and the exported password, without Demand.

## Supported storage

| Service | OpenDAL service | Auth | Status |
|---|---|---|---|
| Amazon S3 and S3-compatible: Cloudflare R2, Backblaze B2, MinIO, Yandex Object Storage, Wasabi | `s3` | access key | done |
| Local disk or NAS share on the machine | `fs` | none | done |
| Google Drive | `gdrive` | OAuth | done |
| Dropbox | `dropbox` | OAuth | done |
| OneDrive | `onedrive` | OAuth | done |
| Yandex Disk | `yandex-disk` | OAuth | done |
| Demand storage (the operator's bucket) | `s3` | operator's keys | done |
| SFTP | `sftp` | key | planned |
| Box, Mega | none in OpenDAL 0.59 | OAuth | planned |

Targets are added on the Storage page. Their secrets (the S3 secret key, a
drive's refresh token) are sealed with the master key, like cloud keys, and
are never sent back to the browser. **Test** writes, reads and deletes a small
file under `<root>/.demand-check` from one of the owner's online machines.

## Cloud drives

The Storage page lists Google Drive, Dropbox, OneDrive and Yandex Disk.
**Connect** runs the OAuth 2.0 authorization code flow with PKCE (the
[`oauth2`](https://crates.io/crates/oauth2) crate, as sign-in does):

1. `GET /storage/oauth/<drive>` (signed in) creates the PKCE verifier and a
   random `state`, keeps both with the account id in an encrypted cookie for
   10 minutes, and redirects to the provider's consent page.
2. The provider redirects to `/storage/oauth/<drive>/callback`. The callback
   requires the same signed-in account, the same drive and the same `state`;
   otherwise it refuses.
3. The code and verifier are traded for tokens. Without a refresh token the
   drive is refused. The refresh token is sealed with the master key and
   stored as the target's secret; the target is named after the provider and
   writes under the folder below.

Before each job (backup, restore, test, snapshot list) the control plane
trades the refresh token for an access token, reusing one only while it has
30 minutes left, and sends the agent `OAuthLocation { service, root,
access_token }`. The agent opens OpenDAL with `root` and `access_token` only;
it never sees the refresh token or the client secret. A refresh token the
provider rotates (Microsoft, Yandex) is sealed and stored again.

Each operator registers their own app per provider and sets
`<PREFIX>_CLIENT_ID` and `<PREFIX>_CLIENT_SECRET`
([configuration](../configuration.md)). A drive without them is shown
disabled; admins see the variables and the redirect URI to register, which is
always `$APP_URL/storage/oauth/<drive>/callback`.

| Drive | Prefix | Register at | Scopes | Folder |
|---|---|---|---|---|
| Google Drive | `GDRIVE` | Google Cloud console: OAuth client, type "Web application"; enable the Drive API | `drive.file` (only files the app created) | `Demand/` |
| Dropbox | `DROPBOX` | Dropbox App Console: scoped app, access "App folder"; permissions `files.metadata.read`, `files.content.read`, `files.content.write`, `account_info.read` | the same | the app folder, `Apps/<app name>/` |
| OneDrive | `ONEDRIVE` | Microsoft Entra admin center: app registration for "personal Microsoft accounts and organizational directories", platform "Web", a client secret | `Files.ReadWrite offline_access` | `Demand/` |
| Yandex Disk | `YANDEX_DISK` | oauth.yandex.com: app for "Web services" | `cloud_api:disk.read`, `cloud_api:disk.write`, `cloud_api:disk.info`, chosen in the app | `Demand/` |

OneDrive and Yandex Disk use whole-drive scopes rather than
`Files.ReadWrite.AppFolder` and `cloud_api:disk.app_folder`: OpenDAL 0.59
addresses OneDrive paths as `/me/drive/root:` and Yandex Disk paths as
`disk:/`, which app-folder tokens cannot reach. Demand only writes under
`Demand/`.

Known limit: a job that runs longer than its access token lives (an hour for
Google and Microsoft, four for Dropbox) fails when the token expires. Jobs
start with at least 30 minutes left.

## Demand storage

When the operator sets `DEMAND_STORAGE_BUCKET`, its keys and
`DEMAND_STORAGE_ROLE_ARN`, every account gets a target named "Demand
storage", listed first on the Storage page and offered by default on a
server's Backups tab until the server's settings are saved. It cannot be
deleted. Repositories live at `<bucket>/<account id>/<server id>`. Without
these variables there is no such target; with the bucket but no role, control
logs at start why Demand storage is off.

Each account may use `DEMAND_STORAGE_QUOTA_GB` (default 5). Usage is the sum
of the repository sizes the agent reports: after every job the control plane
lists the server's snapshots, and the agent adds the size of the repository's
packs. Sizes are stored per target and server in `storage_usage`. A server's
sizes are dropped when it is deleted or moves to other storage; its old
repository stays in the bucket uncounted. An agent too old to report the size
leaves the last recorded one. A backup is refused once the account's usage
reaches the quota, or when the server's largest known snapshot addition would
not fit. Backups that are running hold their estimate until they end, so two
servers of one account cannot both pass the check against the same free
space. The error and the Storage page suggest keeping fewer snapshots or
connecting the user's own cloud.

### Keys per account

Account owners control their agents, so the bucket's own keys never leave
control. For each job, check and snapshot list, control calls STS
`AssumeRole` on `DEMAND_STORAGE_ROLE_ARN` with the operator's keys and an
inline session policy, and sends the agent only the temporary access key,
secret and session token. The session policy allows `s3:GetObject`,
`s3:PutObject`, `s3:DeleteObject` and `s3:AbortMultipartUpload` on
`arn:aws:s3:::<bucket>/<account id>/*`, and `s3:ListBucket` on the bucket
only for the `s3:prefix` `<account id>/*`. AWS grants the intersection of the
role's policy and the session policy, so the keys reach one account's folder
whatever the role allows. They last one hour; a job that runs longer fails
when they expire.

Setup on AWS:

1. A role whose policy allows the actions above on the bucket and its
   objects, for example `s3:GetObject`, `s3:PutObject`, `s3:DeleteObject`,
   `s3:AbortMultipartUpload` on `arn:aws:s3:::<bucket>/*` and
   `s3:ListBucket` on `arn:aws:s3:::<bucket>`.
2. A trust policy on that role that lets the operator's IAM user assume it:
   `{"Effect": "Allow", "Principal": {"AWS": "arn:aws:iam::<account>:user/<user>"}, "Action": "sts:AssumeRole"}`.
3. A policy on that user allowing `sts:AssumeRole` on the role's ARN. Its
   access keys go in `DEMAND_STORAGE_ACCESS_KEY_ID` and
   `DEMAND_STORAGE_SECRET_ACCESS_KEY`, the role's ARN in
   `DEMAND_STORAGE_ROLE_ARN`.

With `DEMAND_STORAGE_ENDPOINT` set, STS is called on that endpoint. MinIO
serves `AssumeRole` there: the keys must belong to a MinIO user (not the root
user) whose policy covers the bucket, `DEMAND_STORAGE_ROLE_ARN` may be any
ARN-shaped value such as `arn:aws:iam::minio:role/demand` (MinIO ignores it),
and the session policy narrows the user's rights the same way. Services
without STS, such as Cloudflare R2, cannot back Demand storage.

## Space

The Storage page shows used and free space for each target, cached for five
minutes and dropped after each job:

| Kind | Source |
|---|---|
| Google Drive | `about.get` `storageQuota` (`limit`, `usage`); no limit on unlimited plans |
| Dropbox | `users/get_space_usage`: `allocation.allocated` with `used` for a personal account; for a team, the team's `allocated` and `used`, or the member's cap when it leaves less room |
| OneDrive | `GET /me/drive` `quota` (`total`, `used`, `remaining`) |
| Yandex Disk | `GET /v1/disk` (`total_space`, `used_space`) |
| S3 | no quota; only the size of Demand's repositories |
| Local disk | the disk under the folder on each machine, as its agent reports it with each snapshot list; the page shows the machine with the least free space |
| Demand storage | the account's usage out of its quota |

The control plane calls the drive APIs itself with an access token. Every
target also shows what Demand's repositories take. Before a backup the
control plane refuses when the known free space is lower than the largest
amount any known snapshot of the server added; without such an estimate, or
without a known free space, it does not check. For a local folder only the
reading of the server's own machine counts, and only if it is under ten
minutes old: space freed since an older reading would otherwise never be
seen, because a refused backup never lists again.

### S3 settings

| Field | Amazon S3 | S3-compatible |
|---|---|---|
| Endpoint | empty: `https://s3.<region>.amazonaws.com` | the service's URL, such as `http://minio:9000` |
| Region | the bucket's region; empty means `us-east-1`, and a bucket elsewhere is refused | `auto` for R2; any value the service accepts, `us-east-1` for MinIO |
| Prefix | optional folder inside the bucket | same |

Requests use path-style addressing (`<endpoint>/<bucket>/<key>`), OpenDAL's
default, which MinIO and other self-hosted services need and AWS accepts.
Only the target's own settings count: the agent turns off OpenDAL's loading
of `AWS_*` variables, `~/.aws` profiles and EC2 instance credentials, so the
machine's AWS setup never changes where a target writes or which keys sign
it.

The S3 path has been run end to end (Test, snapshot after stop, list,
restore) against LocalStack 4.4 as an S3-compatible service.
`crates/agent/tests/backup_s3.rs` is an ignored round trip against any
bucket named by `DEMAND_TEST_S3_*` variables; run it with
`cargo test -p demand-agent --test backup_s3 -- --ignored`. MinIO and Amazon
S3 themselves are not yet tested.

Each server has its own repository at `<target root>/<server id>` and its own
password, generated on first use and sealed in the control plane. The owner
can show and copy it on the server's Backups tab.

## Server settings

| Setting | Default | Meaning |
|---|---|---|
| Target | none | where the server's snapshots go; none turns backups off |
| `keep_snapshots` | 10 | newest snapshots kept by `forget` |
| After stop | on | snapshot each time the server stops |

## Snapshot job

The control plane queues jobs per server, one at a time; a second request
while one runs is refused, and so is starting the server. Jobs come from the
Backups tab (**Back up now**, **Restore**) and from a stop: when a server
with a target and "after stop" on goes from running to offline after a stop,
a snapshot is queued.

While a job runs the machine is held: a cloud machine does not sleep and
cannot be deleted until the job ends.

On the machine:

1. The agent refuses unless the server is stopped and no other job runs for
   it. Online snapshots (`snapshot_every`, with the overlay's
   `online_snapshot` commands) are planned.
2. The job runs in a child process, `demand-agent backup-worker`, with
   `nice 19` and the idle I/O class, so a running game on the same machine
   keeps its CPU and disk. The worker also keeps rustic's own runtime out of
   the agent's event loop.
3. `rustic_core` opens the repository, creates it on first use with zstd
   level 3, and backs up the data directory as `/data`, minus the overlay's
   `backup.exclude` (no overlay defines one yet). Its cache is
   `<data-dir>/cache`.
4. The new snapshot is verified: its tree is read back and the file count and
   size must match the backup summary, and every pack it added is read and
   its SHA-256 compared with the pack id.
5. Retention runs `forget` with `keep_snapshots`, then `prune` when anything
   was forgotten.
6. Progress (stage, percent, bytes) streams to the control plane and the
   Backups tab polls it.

## Restore

The owner picks a snapshot on the Backups tab and confirms; the server must
be stopped and its machine connected. The agent restores into
`<data>.restoring`, then swaps it in and keeps the old directory as
`<data>.previous` until the swap succeeds; on failure the old data is put
back.

## Recovery kit

**Download recovery kit**, on each target of the Storage page and on a
server's Backups tab, saves a JSON file. With it and access to the storage,
backups can be restored without Demand, with `demand-restore` (below),
`restic` or `rustic`. It holds repository passwords, so keep it safe; it
never holds S3 secret keys, OAuth tokens or client secrets.

```json
{
  "format": "demand-recovery-kit",
  "version": 1,
  "createdAt": 1797592669,
  "target": {
    "name": "R2",
    "kind": "s3",
    "service": "s3",
    "endpoint": "https://<account>.r2.cloudflarestorage.com",
    "region": "auto",
    "bucket": "games",
    "root": "demand"
  },
  "servers": [
    { "serverId": "0193…", "serverName": "Survival", "repository": "demand/0193…", "password": "…" }
  ]
}
```

- `version` grows when readers must change; fields are only added otherwise.
- `target.kind` is `s3`, `local`, `gdrive`, `dropbox`, `onedrive`,
  `yandexDisk` or `managed`; `target.service` is the OpenDAL service that
  reads it (`s3`, `fs`, `gdrive`, `dropbox`, `onedrive`, `yandex-disk`).
- `endpoint`, `region` and `bucket` appear for S3 and Demand storage only.
- `root` is the folder that holds the repositories: the bucket prefix, the
  absolute local folder, the drive folder, or the account id in Demand
  storage. `repository` is the server's repository from the storage's root.
- The target's kit lists every server that backs up to it; the server's kit
  lists that server only.

## Restore without Demand

`demand-restore` (`crates/restore`) restores a server's backups when its
Demand instance, or the whole Demand host, is gone. It needs the recovery kit
and access to the storage; it does not talk to Demand.

```sh
demand-restore                          # prompts for everything
demand-restore --kit kit.json --server Survival --snapshot latest --out ./survival
demand-restore list --kit kit.json      # every server and its snapshots
```

The interactive flow: pick a server from the kit, see its snapshots (time,
id, file count, size; newest first), pick one (the latest by default), pick
an empty or new output folder, restore with a progress bar, and compare the
restored files and bytes with what the snapshot holds. Without a terminal
nothing is asked: a missing value is an error naming its flag, and the
snapshot defaults to the latest.

Storage credentials are asked at run time, or read from flags or variables,
and kept in memory only:

| Kit service | Asked for | Flags / variables |
|---|---|---|
| `s3` | access key id, secret, optional session token | `--access-key-id`, `DEMAND_RESTORE_ACCESS_KEY_ID`, `DEMAND_RESTORE_SECRET_ACCESS_KEY`, `DEMAND_RESTORE_SESSION_TOKEN` |
| `s3`, kind `managed` | the same; Demand issued these keys per job, so after the instance is lost **the Demand operator** must supply keys that can read `<bucket>/<account id>/` | the same |
| `fs` | the folder that holds the repositories, default the kit's `root` | `--local-root` |
| `gdrive`, `dropbox`, `onedrive`, `yandex-disk` | a browser sign-in | `--client-id`, `--client-secret`, `DEMAND_RESTORE_<DRIVE>_CLIENT_ID`, `DEMAND_RESTORE_<DRIVE>_CLIENT_SECRET`, `--access-token`, `--redirect-port` |

Drive sign-in is the authorization code flow with PKCE for desktop apps
(RFC 8252): the tool listens on `http://127.0.0.1:<random port>/callback`,
opens the browser at the provider's consent page (and prints the URL), and
trades the code for an access token. It asks for read-only scopes where the
provider has one that reaches Demand's folder (`Files.Read` on OneDrive, no
`files.content.write` on Dropbox). `<DRIVE>` is `GDRIVE`, `DROPBOX`,
`ONEDRIVE` or `YANDEX_DISK`.

The desktop OAuth app is registered by whoever distributes the tool, and it
must be able to see what Demand wrote:

- **Google Drive:** `drive.file` only reaches files created by the same
  Google Cloud project, so add an OAuth client of type "Desktop app" in the
  project of Demand's web client. Google accepts any loopback port.
- **Dropbox:** the app folder belongs to one app, so use Demand's app key
  (PKCE needs no secret) and register
  `http://127.0.0.1:<port>/callback` as a redirect URI; pass the same port
  with `--redirect-port`.
- **OneDrive:** add the platform "Mobile and desktop applications" with
  `http://127.0.0.1` to any registration that allows personal accounts;
  Microsoft ignores the port for loopback addresses.
- **Yandex Disk:** any app with the Disk scopes; register the redirect URI
  with a fixed port and pass `--redirect-port`.

With `--access-token` the sign-in is skipped. The token must outlive the
restore: access tokens last an hour at Google and Microsoft.

### Builds

```sh
cargo build -p demand-restore                       # debug, target/debug/demand-restore
cargo build -p demand-restore --release             # lean: LTO, one codegen unit, stripped
```

The binary depends on `demand-backup-core` (`crates/backup-core`, shared with
the agent: opening a repository's storage, listing and restoring snapshots),
`rustic_core`, `clap`, `dialoguer`, `indicatif`, `oauth2` and `webbrowser`;
not on control or volt. `rustic_backend`'s `opendal` feature compiles 24
OpenDAL services (23 on Windows; S3, fs and the four drives among them) and
cannot be narrowed, so the binary carries them.

Cross-compiling from one machine, with the Rust targets added by `rustup
target add <target>`:

| Target | Command | Notes |
|---|---|---|
| Linux x86_64, static | `cargo zigbuild -p demand-restore --release --target x86_64-unknown-linux-musl` | [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild) with Zig installed |
| Linux arm64 | `cargo zigbuild -p demand-restore --release --target aarch64-unknown-linux-musl` | the same |
| Windows x86_64 | `cargo xwin build -p demand-restore --release --target x86_64-pc-windows-msvc` | [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) downloads the MSVC SDK |
| macOS arm64 / x86_64 | `cargo build -p demand-restore --release --target aarch64-apple-darwin` (and `x86_64-apple-darwin`) | on a Mac; `cargo zigbuild` works from Linux with a macOS SDK |

The TLS stack is rustls with `ring`, so no OpenSSL is needed on any target.

## Planned

- SFTP targets; Box and Mega once OpenDAL has services for them.
- Per-prefix short-lived credentials for Demand storage.
- Online snapshots for eggs with `online_snapshot`.
- Restore on start for cold cloud machines, and VM deletion only after a
  verified snapshot.
- Eviction of least recently played servers to storage on full disks.
- The snapshot list is cached in memory in the control plane; after a restart
  it is read again from the machine when it is online.
