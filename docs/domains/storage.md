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

The repository format is restic's, so an owner can restore with the `restic`
or `rustic` CLI and the exported password, without Demand.

## Supported storage

| Service | OpenDAL service | Auth | Status |
|---|---|---|---|
| Amazon S3 and S3-compatible: Cloudflare R2, Backblaze B2, MinIO, Yandex Object Storage, Wasabi | `s3` | access key | done |
| Local disk or NAS share on the machine | `fs` | none | done |
| Google Drive | `gdrive` | OAuth | planned |
| Dropbox | `dropbox` | OAuth | planned |
| OneDrive | `onedrive` | OAuth | planned |
| SFTP | `sftp` | key | planned |

Targets are added on the Storage page. Their secrets (the S3 secret key) are
sealed with the master key, like cloud keys, and are never sent back to the
browser. **Test** writes, reads and deletes a small file under
`<root>/.demand-check` from one of the owner's online machines.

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

## Planned

- Google Drive, Dropbox, OneDrive and SFTP targets, with OAuth tokens sealed
  and refreshed by the control plane and a short-lived token per job.
- Online snapshots for eggs with `online_snapshot`.
- Restore on start for cold cloud machines, and VM deletion only after a
  verified snapshot.
- Eviction of least recently played servers to storage on full disks.
- The snapshot list is cached in memory in the control plane; after a restart
  it is read again from the machine when it is online.
