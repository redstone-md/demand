# Editions

Demand is open-core. Self-hosted is the open edition; SaaS is the same code
plus the `saas` crate and services that only Demand can run.

| Feature | Self-hosted | SaaS |
|---|---|---|
| Control plane, agent, edge | yes | yes |
| Every egg, overlays, voice companions | yes | yes |
| Own cloud accounts and own machines | yes | yes |
| Snapshots to any storage, sleep and wake | yes | yes |
| Making room by itself, limits, budgets, roles, share links | yes | yes |
| English and Russian UI | yes | yes |
| Database | SQLite, PostgreSQL optional | PostgreSQL |
| Edge | on the owner's machine | Demand's edge nodes behind TurtleGuard |
| Capacity rented through Demand (turtle.ac pool) | no | yes |
| Prepaid balance, Stripe, YooKassa | no | yes |
| Partner marketplace and payouts | no | yes |
| Discord bot hosted by Demand | no, run your own | yes |

## Rules for the split

- Open code never depends on the `saas` crate. The SaaS binary adds it at the
  composition root behind the `saas` Cargo feature.
- A feature that needs Demand's infrastructure (rented capacity, payments,
  hosted edge) is SaaS. A feature an owner can run on their own hardware is
  open.
- The licence of the open edition is chosen before the first public release
  and recorded as an ADR.
