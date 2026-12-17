# Storage

Server data lives in the owner's storage as encrypted, deduplicated
snapshots. The agent writes them directly; data never passes through the
control host.

## Libraries

| Crate | Role |
|---|---|
| [`rustic_core`](https://github.com/rustic-rs/rustic_core) | restic-compatible repository: chunking, deduplication, zstd, encryption, `forget` and `prune` |
| [`opendal`](https://github.com/apache/opendal) | one API over the storage services below |

Both are maintained: `rustic_core` 0.14.0 (2026-11), `opendal` 0.60.0
(2026-12). The repository format is restic's, so an owner can restore with the
`restic` or `rustic` CLI without Demand.

## Supported storage

| Service | OpenDAL service | Auth |
|---|---|---|
| Amazon S3 and S3-compatible: Cloudflare R2, Backblaze B2, MinIO, Yandex Object Storage, Wasabi | `s3` | access key |
| Google Drive | `gdrive` | OAuth |
| Dropbox | `dropbox` | OAuth |
| OneDrive | `onedrive` | OAuth |
| SFTP | `sftp` | key |
| Local disk or NAS share | `fs` | none |

OAuth tokens are stored with the same envelope encryption as cloud keys and
refreshed by the control plane. The agent receives a short-lived access token
for each job.

## Snapshot job

1. The server is stopped, or `save` commands have flushed the world.
2. `rustic_core` backs up the data directory, minus the overlay's
   `backup.exclude`.
3. The agent runs it under `nice 19` and `ionice -c3` at zstd level 3.
4. The new snapshot is checked: its tree is read back and the file count and
   size match the source.
5. Retention runs `forget` with the server's `keep_snapshots`; `prune` runs
   weekly.

The repository password is generated per server and stored encrypted in the
control plane. The owner can export it to restore without Demand.

## Restore

The agent restores the latest verified snapshot, or one the owner picks, into
an empty data directory. On fixed machines with the data still on disk,
restore is skipped.
