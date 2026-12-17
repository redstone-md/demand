# 0001. Build the control plane on volt.rs

- Status: accepted
- Date: 2026-12-17

## Context
The control plane needs a web UI, typed server logic in Rust and a small
footprint, since self-hosted instances run on small machines.

## Decision
Use [volt.rs](https://github.com/redstone-md/volt.rs): React pages with Rust
loaders, actions and API routes in one native binary. Background work runs as
`App::task`.

## Consequences
- One binary, no Node.js in production, and typed TypeScript from Rust models.
- volt.rs has no WebSocket support. The agent gateway runs its own listener
  (tonic gRPC and a WebSocket endpoint) as a task in the same process. Adding
  WebSocket support to volt.rs itself is an option, since the same team owns it.
