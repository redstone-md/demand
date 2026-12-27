# 0010. Podman instead of a runtime of our own

- Status: accepted
- Date: 2026-12-27
- Supersedes: [0004](0004-daemonless-runtime.md)

## Context
[ADR 0004](0004-daemonless-runtime.md) planned a built-in runtime, so that a 1 GB machine need not carry Docker's
daemons (127 MB idle). It was never built: until now the agent ran containers through Docker only. A runtime of our
own means keeping up with images, networks, cgroups and SELinux ourselves.

Podman does that work without a daemon: systemd listens on its socket and starts the service while someone is
connected, and the service answers Docker's requests, which the agent already speaks.

## Decision
- The agent uses Docker or Podman 4.3 and newer through the same code (`crates/agent/src/servers/docker/`). On a
  machine with both it takes Docker, unless only Podman has servers running or the owner chose Podman.
- Podman is the default where neither is installed: new cloud machines, and `agent.sh --install-engine`. Where the
  system has no Podman or one that is too old, they install Docker.
- Docker stays supported: NAS systems have it and offer no Podman.
- The panel stays on Docker Compose.

## Consequences
- No own runtime to write or test. Two engines to test instead: `cargo test -p demand-agent --bins -- --ignored`
  runs a real container through the one that is there.
- Podman's differences the agent has to know: it hangs up on a console connection that asks for no output, and
  keeps containers from the host's folders under SELinux unless told otherwise.
- The agent runs as root and uses Podman's system socket. Rootless Podman is out of scope.
