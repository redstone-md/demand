# Roadmap

## 1. Self-hosted MVP

- Control plane on volt.rs with SQLite, English and Russian UI.
- Agent with the built-in runtime and the Docker runtime.
- Own machines and one cloud: AWS EC2 (done: create, sleep and wake on start; spot machines, not yet tried on real AWS).
- Eggs: Minecraft Java (vanilla, Paper, Fabric), TeamSpeak 3.
- Snapshots to S3-compatible storage and local disk (done: after stop and on demand, verified, with retention and restore).
- Sleep on idle (done for Minecraft and Steam games that answer A2S: the agent
  counts players, an empty server stops after `idle_after` minutes and its cloud machine sleeps),
  start from the UI (done), machines that make room by themselves, with optional limits (done).
- Web console and file manager (done).
- Docker Compose and the Unraid templates (done: `deploy/`; images not published yet).
- The resource-budget test on a 1 vCPU / 1 GB VM.

## 2. Wake and reach

- Edge with `minecraft`, `bedrock` and `first-contact` wake handlers.
- SFTP storage; Box and Mega once OpenDAL supports them.
- More clouds: Google Compute Engine (done, not yet tried on the real one), Hetzner, Yandex Cloud; then Azure and Oracle.
- Full egg catalog import with overlays for the most played games.
- Budgets with credit projection.
- TrueNAS, CasaOS, Umbrel, Proxmox templates.

## 3. SaaS

- PostgreSQL, the `saas` crate, prepaid balance with Stripe and YooKassa.
- turtle.ac capacity pool and hosted edge behind TurtleGuard.
- Partner marketplace and payouts.
- Hosted Discord bot and share links.
