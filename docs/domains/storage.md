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
   30 minutes, and redirects to the provider's consent page.
2. The provider redirects to `/storage/oauth/<drive>/callback`, or, with the
   built-in Google Drive client, to a loopback address whose page the owner
   pastes back (below). Either way the panel requires the same signed-in
   account, the same drive and the same `state`; otherwise it refuses.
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
always `$APP_URL/storage/oauth/<drive>/callback`. Google Drive is the
exception: it works with no setup, through the client built into Demand.

### Google Drive without setup

When `GDRIVE_CLIENT_ID` is unset, the panel uses Demand's own OAuth client of
type "Desktop app" (crate `demand-oauth-clients`, shared with
`demand-restore`). Google treats the secret of an installed app as
non-confidential, so it ships in the source; PKCE protects the code. A
desktop client may only redirect to a loopback address, so the panel asks for
`http://127.0.0.1:47913/storage/oauth/gdrive/callback`. Google lets a desktop
app choose any loopback port; 47913 is fixed so the address is predictable,
and nothing is expected to listen on it.

1. **Connect** opens Google in a new tab, and the card shows a step: after
   allowing access, the browser opens a page that does not load.
2. The owner copies that page's full address from the address bar and pastes
   it into the card, then presses **Finish**.
3. The `finish_drive` action reads `state` and `code` from the address (a
   bare code is taken too; the cookie and the PKCE verifier still tie it to
   this browser), checks it against the same pending cookie as the callback
   and stores the drive. It tells apart an expired attempt, one started by
   another account, an address from another attempt, a refused consent
   (`error=access_denied`) and text that holds no code. The cookie stays
   while the paste can be corrected.

Until Demand's Google app passes verification, Google shows an "unverified
app" warning (open **Advanced**, then continue), and while the app is in
Testing mode only the test users added to it can connect.

To have Google redirect straight back to the panel, register your own client
of type "Web application" with the redirect URI
`$APP_URL/storage/oauth/gdrive/callback`, enable the Drive API, and set
`GDRIVE_CLIENT_ID` and `GDRIVE_CLIENT_SECRET`. Drives connected with one client
keep working only with that client: changing it means connecting them again.
`drive.file` reaches only files created through the client's Google Cloud
project, so `demand-restore` must sign in with a client of the same project
([restore.md](restore.md)).

The hosted (SaaS) edition will use a web client with an automatic redirect;
the mode follows from which client is in use, with no extra setting.

| Drive | Prefix | Register at | Scopes | Folder |
|---|---|---|---|---|
| Google Drive | `GDRIVE` | optional, see above: Google Cloud console, OAuth client, type "Web application"; enable the Drive API | `drive.file` (only files the app created) | `Demand/` |
| Dropbox | `DROPBOX` | Dropbox App Console: scoped app, access "App folder"; permissions `files.metadata.read`, `files.content.read`, `files.content.write`, `account_info.read` | the same | the app folder, `Apps/<app name>/` |
| OneDrive | `ONEDRIVE` | Microsoft Entra admin center: app registration for "personal Microsoft accounts and organizational directories", platform "Web", a client secret | `Files.ReadWrite offline_access` | `Demand/` |
| Yandex Disk | `YANDEX_DISK` | oauth.yandex.com: app for "Web services" | `cloud_api:disk.read`, `cloud_api:disk.write`, `cloud_api:disk.info`, chosen in the app | `Demand/` |

OneDrive and Yandex Disk use whole-drive scopes rather than
`Files.ReadWrite.AppFolder` and `cloud_api:disk.app_folder`: OpenDAL 0.59
addresses OneDrive paths as `/me/drive/root:` and Yandex Disk paths as
`disk:/`, which app-folder tokens cannot reach. Demand only writes under
`Demand/`.

Access tokens live an hour for Google and Microsoft and four for Dropbox,
and a first backup of a large world can take longer. While a snapshot or
restore on a drive runs, the control plane sends the agent a `BackupToken`
every 20 minutes, each with at least 30 minutes left. The agent passes it
to the backup worker on its stdin, and the worker's `TokenBackend`
(`crates/backup-core`) reopens OpenDAL with the newest token before its
next request. The refresh token stays in the control plane. An agent older
than this message ignores it, and its jobs still end when the first token
expires. Listing snapshots and testing storage are short and get no new
tokens. Every job, including the backup of a
release and the restore of a wake ([lifecycle.md](lifecycle.md#on-demand)),
asks for a token when it is queued, so a restore after days of sleep gets a
fresh one. A release whose backup fails keeps the machine.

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
target also shows what Demand's repositories take. When over 90 % of a target
is in use, its card and the Backups tab of the servers that use it warn.

Before a backup writes anything, the agent compares the free space with what
the snapshot may add, and refuses with both sizes when it would not fit. Free
space is what the control plane sends (`TakeSnapshot.free_bytes`: the drive's
or Demand storage's quota) or, for a local folder, what the filesystem under it
says at that moment. The estimate is `expected` in
`crates/agent/src/backup/room.rs`:

| Repository | The snapshot may add |
|---|---|
| no snapshot yet | the size of the server's files |
| one snapshot | the size of the files changed since |
| more | the same, or the largest growth of the earlier snapshots after the first, whichever is smaller |

It is an estimate: a server that suddenly adds much more than ever before can
still fill the storage. S3 reports no free space, so nothing is checked there.
An agent older than this does not check; for it the control plane refuses when
the free space is lower than the largest amount any known snapshot added. For
a local folder it then trusts only a reading of the server's own machine under
ten minutes old, since a refused backup never reads the disk again.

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
| After stop | on | snapshot each time the server stops, and after a crash |

## Snapshot job

The control plane queues jobs per server, one at a time; a second request
while one runs is refused, and so is starting the server; only a
[check](#checks) gives way to both. Jobs come from the
Backups tab (**Back up now**, **Restore**) and from a stop: when a server
with a target and "after stop" on goes from running to offline after a stop,
a snapshot is queued.

A crash queues one too. Its files may be damaged, so the snapshot has the
tag `after-crash` and the list marks it. Retention counts these apart: the
newest 3 are kept beside `keep_snapshots` of the others, so a server that
keeps crashing never pushes out its last good snapshot. The release of a
server that failed to stop cleanly is marked the same way. An agent older
than this cannot mark snapshots, so the panel takes none after a crash there
and the Backups tab says so.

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
5. Retention runs `forget` with `keep_snapshots` (snapshots after a crash are
   counted apart), then `prune` when anything
   was forgotten. A `prune` that fails, as it does when an older snapshot
   misses data, is logged and does not fail the backup.
6. Progress (stage, percent, bytes) streams to the control plane and the
   Backups tab polls it.

The first backup after a [failed check](#checks) begins with a repair, since a
plain one would trust the repository's index and leave out what is broken. The
agent reads the whole repository, deletes files whose content proves damaged
twice, and builds the index anew; then everything missing is stored again. A
file that cannot be read is never deleted.

## Checks

About once a week Demand proves that a server's newest snapshot restores. The
Backups tab shows when ("Checked yesterday"), and **Check now** starts one at
once.

The agent runs a check as a job of the same `backup-worker`:

1. It restores the snapshot into `<server id>.checking` beside the data
   directory. The server's own files are neither read nor written.
2. Every restored file is hashed from the disk and compared with the
   snapshot, and so are the number of files and their sizes. A restore alone
   does not compare hashes, and rustic's cache is not used.
3. The folder is deleted however it ends. One left by a crash is deleted when
   the agent starts, and the worker ends by itself when its agent dies.

A check never keeps people from playing. When the server starts, or a backup,
restore, copy or removal of it begins, the check is ended and runs another
time. A check does not count as the server being busy. One check runs per
machine at a time, and only if the disk has room for the copy plus 1 GiB.

Every 5 minutes the control plane looks for a server that sleeps on a
connected machine, with a newest snapshot not checked yet and the last check a
week or more ago. The checks of all servers are spread over a day, those
waiting longest first. A check that gave way or could not run rests for 6
hours. The result is kept per snapshot in `backup_checks`.

| Result | What to do |
|---|---|
| `missing`: part of the backups is gone | connect the network folder, if it is one; otherwise make a new backup |
| `damaged`: files in the storage are damaged | make a new backup |
| `password`: the kept password does not open them | choose another storage, then make a new backup |
| `different`: the restored files differ | make a new backup, then check it |

A storage that cannot be reached and a full disk say nothing about the backup:
they are shown as the end of the job, not as a result.

Limits:

- No machine is woken, created or kept on for an automatic check, since that
  costs money. A cloud machine that sleeps right after its server's backup
  is hardly ever checked by itself; **Check now** works while it is on, and
  holds it until the check ends.
- A check downloads the whole snapshot, which some storages charge for.
- A check gives way to its own server only. Other servers on the machine keep
  playing beside it: it runs with the lowest CPU and disk priority.
- After a repair older snapshots stay in the list, but those that need lost
  data do not restore.
- An agent older than this is not asked for checks; the button says so.

## Deleting backups with a server

Deleting a server leaves its repository in the storage unless the owner ticks
**Also delete its backups**, which is off by default. The question shows the
storage, the number of snapshots and their size when known. It needs the right
to delete the server and the right to manage its backups.

An agent does it (`DeleteRepository`), since only agents reach the storage:

| Storage | Who deletes |
|---|---|
| Local folder | only the server's own machine: the folder is on its disk |
| S3, drives, Demand storage | the server's machine, or any other online machine of the owner |

1. The server must be stopped. When no machine can do it (none online, no
   machine for a local folder, an agent too old), the checkbox is disabled
   with the reason, and the action refuses. Nothing is deleted.
2. The agent deletes `<target root>/<server id>/` and checks that nothing is
   left. It refuses a location whose last folder is not the server's id, and
   an id with anything but letters, digits and `-`. A repository known to
   have data that is not found is an error, such as a NAS share that is not
   mounted. A folder that is a link is refused.
3. Only then the server is deleted, with its backup settings and password. If
   step 2 fails, the server stays and can be deleted again; until then its
   remaining snapshots may be incomplete.

The page waits up to 50 seconds; a longer deletion goes on and the server
leaves the list when it ends. A restart of the panel in between keeps the
server. Limits:

- Only the storage in use now is cleaned. Snapshots in a storage the server used
  earlier stay there, and so does a local folder on an earlier machine.
- Google Drive moves the folder to its trash and empties it after 30 days.
- A bucket with versioning keeps the old versions by its own rules.

## Restore

The owner picks a snapshot on the Backups tab and confirms; the server must
be stopped and its machine connected. A wake restores the latest snapshot by
itself once the new machine's agent is connected. After the swap the agent
writes the `<data>.installed` marker, so the egg's installer does not run over
the restored files. The agent restores into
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

`demand-restore` restores a snapshot from a recovery kit with no Demand instance. See [restore.md](restore.md).

## Planned

- SFTP targets; Box and Mega once OpenDAL has services for them.
- Per-prefix short-lived credentials for Demand storage.
- Online snapshots for eggs with `online_snapshot`.
- Restore on start for cold cloud machines, and VM deletion only after a
  verified snapshot.
- Eviction of least recently played servers to storage on full disks.
- The snapshot list is cached in memory in the control plane; after a restart
  it is read again from the machine when it is online.
