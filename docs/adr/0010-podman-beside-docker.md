# 0010. Podman instead of a runtime of our own

- Status: accepted
- Date: 2026-12-27
- Supersedes: [0004](0004-daemonless-runtime.md)

## Context
[ADR 0004](0004-daemonless-runtime.md) planned a built-in runtime, so that a 1 GB machine need not carry Docker's
daemons. It was never built: until now the agent ran containers through Docker only. A runtime of our
own means keeping up with images, networks, cgroups and SELinux ourselves.

Podman does that work without a daemon: systemd listens on its socket and starts the service while someone is
connected, and the service answers Docker's requests, which the agent already speaks.

Memory in use beyond the bare system, measured on 2026-12-27 on Ubuntu 24.04 with 1 GB:

| | idle | one container, its console followed |
|---|---|---|
| Docker 29.10 | 38 MiB | 52 MiB |
| Podman 4.9 | none | 14 MiB |

## Decision
- The agent uses Docker or Podman 3.4 and newer through the same code (`crates/agent/src/servers/docker/`). On a
  machine with both it takes Docker, unless only Podman has servers running or the owner chose Podman.
- Podman is the default where neither is installed: new cloud machines, and `agent.sh --install-engine`. Where the
  system has no Podman or one that is too old, they install Docker.
- Docker stays supported: NAS systems have it and offer no Podman.
- The panel stays on Docker Compose.

## Consequences
- Some 40 MiB more for the game, so the panel counts 448 MiB for the system instead of 512
  (`machines/domain/capacity.rs`). A runtime without any service would save a little more.
- No own runtime to write or test. Two engines to test instead: `cargo test -p demand-agent --bins -- --ignored`
  runs a real container through the one that is there. It passed on Podman 3.4 (Ubuntu 22.04), 4.3 (Debian 12),
  4.9 (Ubuntu 24.04) and 5.8 (Fedora 44 with SELinux), and on Docker 29.
- Podman's differences the agent has to know: it hangs up on a console connection that asks for no output, and
  keeps containers from the host's folders under SELinux unless told otherwise.
- Podman gets the ports to publish without an address. Given `0.0.0.0`, netavark 1.4 (Ubuntu 24.04) forwards only
  what is sent to that very address, so nobody reaches the game.
- The agent runs as root and uses Podman's system socket. Rootless Podman is out of scope.
