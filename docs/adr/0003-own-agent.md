# 0003. Write our own agent instead of using Wings

- Status: accepted
- Date: 2026-12-17

## Context
Wings runs eggs, but the panel and the browser connect to it over inbound
HTTPS, so every node needs a public address and a certificate. It has no
player-based idle detection, backs up only locally or to S3, and its footprint
plus Docker does not fit a 1 GB machine.

## Decision
`demand-agent` is a Rust binary that dials out to the control plane, runs
eggs with Wings-compatible behaviour, queries players, and snapshots with
rustic. Wings code (MIT) is the reference for egg semantics.

## Consequences
- Works behind NAT: the agent dials out for control (gRPC) and, while a
  server runs, for game traffic (QUIC tunnel to the edge).
- Sleep, wake, swap and snapshots are first-class.
- Egg compatibility is ours to test: a suite installs and starts a sample of
  eggs on every release.
