# 0005. Snapshot with rustic and OpenDAL

- Status: accepted
- Date: 2026-12-17

## Context
Owners store worlds in S3-compatible storage, Google Drive, Dropbox and
others. Snapshots must be incremental, encrypted and restorable without
Demand.

## Decision
The agent uses `rustic_core` (restic repository format) over `opendal`
services, writing directly from the game machine to the owner's storage.

## Consequences
- Deduplication keeps repeated snapshots of large worlds small.
- Owners can restore with the `restic` or `rustic` CLI.
- Chunking and compression cost CPU, so snapshots run after the game stops,
  at low priority.
