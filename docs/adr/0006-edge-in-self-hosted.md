# 0006. Ship the edge inside the self-hosted binary

- Status: accepted
- Date: 2026-12-17

## Context
Cloud VMs get a new IP on every start, and wake-on-connect needs something
that answers while the game sleeps.

## Decision
The edge is part of the main binary and is on by default in self-hosted. It
can run alone with `demand edge`. SaaS runs its own edge nodes behind
TurtleGuard DDoS protection.

## Consequences
- Players keep one address; Minecraft gets a sleeping MOTD and wake on join.
- In self-hosted all game traffic crosses the machine the edge runs on: the
  control host by default, or the `demand edge` machine. Its bandwidth limits
  the number of players.
- Without an edge, DNS updates remain as a fallback without wake.
