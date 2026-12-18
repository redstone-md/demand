# demand-restore

Restores a Demand server's backups from its recovery kit and the owner's
storage, without Demand. Use it when the Demand instance or its host is gone.

## Build

```sh
cargo build -p demand-restore --release
```

Cross-compiling for Windows, macOS and Linux:
[storage docs](../../docs/domains/storage.md#builds).

## Usage

Download the recovery kit from Demand's Storage page or a server's Backups
tab while you still can, and keep it safe: it holds repository passwords.

```sh
# Interactive: pick a server, a snapshot (latest by default) and a folder.
demand-restore --kit demand-recovery-kit.json

# Unattended.
DEMAND_RESTORE_ACCESS_KEY_ID=... DEMAND_RESTORE_SECRET_ACCESS_KEY=... \
  demand-restore --kit kit.json --server Survival --snapshot latest --out ./survival

# Servers and snapshots in the kit.
demand-restore list --kit kit.json
```

The output folder must be empty or new. After the restore the tool compares
the restored files and bytes with the snapshot and fails on a mismatch.

Credentials are never written to disk:

- **S3:** access key id, secret and optional session token, prompted or from
  `DEMAND_RESTORE_ACCESS_KEY_ID`, `DEMAND_RESTORE_SECRET_ACCESS_KEY`,
  `DEMAND_RESTORE_SESSION_TOKEN`.
- **Demand storage:** the same, but the keys come from the Demand operator,
  since Demand issued them per job.
- **Local folder:** the folder that holds the repositories (`--local-root`),
  the kit's by default.
- **Google Drive, Dropbox, OneDrive, Yandex Disk:** a browser sign-in. The
  desktop app's client comes from `--client-id` / `--client-secret` or
  `DEMAND_RESTORE_<DRIVE>_CLIENT_ID` / `_CLIENT_SECRET`; `--access-token`
  skips the sign-in.

Which OAuth app works for each drive:
[Restore without Demand](../../docs/domains/storage.md#restore-without-demand).
