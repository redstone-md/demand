# 0007. Open-core editions

- Status: accepted
- Date: 2026-12-17

## Context
Demand is both a self-hosted product and a SaaS that resells capacity from
turtle.ac and partners.

## Decision
Self-hosted is open and complete for one owner's hardware and clouds. SaaS
adds the `saas` crate: rented capacity, payments, partner payouts, hosted
edge and bot. See [editions.md](../editions.md).

## Consequences
- Open code never imports SaaS code.
- The open edition's licence is AGPL-3.0: [ADR 0009](0009-agpl.md).
