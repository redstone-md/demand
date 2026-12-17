# 0008. SQL databases only

- Status: accepted
- Date: 2026-12-17

## Context
The volt template ships SQL (SeaORM) and MongoDB repositories side by side.
Every domain would need both, which doubles the storage code. Self-hosted
installs use SQLite; SaaS uses PostgreSQL. Nobody needs MongoDB.

## Decision
`crates/control` supports SQLite, PostgreSQL and MySQL through SeaORM. The
`mongodb` feature and its repositories are removed.

## Consequences
Each domain writes one SeaORM repository and one migration set. A
`mongodb://` `DATABASE_URL` is rejected at start.
