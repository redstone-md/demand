# 0004. Run containers without a daemon on dedicated machines

- Status: superseded by [0010](0010-podman-beside-docker.md)
- Date: 2026-12-17

## Context
Measured on 2026-12-17: an idle `dockerd` used 86 MB RSS and `containerd` 41 MB
with no containers. On a 1 GB VM that memory belongs to the game. NAS
platforms (Unraid, TrueNAS, CasaOS) already run Docker and install apps only
as containers.

## Decision
The agent has two runtimes:
- built-in: `oci-client` pulls egg images, `libcontainer` (youki) runs them in
  namespaces and cgroups v2, with `crun` as a fallback;
- Docker through `bollard`, used when `/var/run/docker.sock` is reachable.

## Consequences
- Dedicated machines run only the agent and the game.
- Three runtime paths to test (`libcontainer`, `crun`, Docker); all must give
  the same mounts, environment and limits.
- The agent runs as root. Hosts with only cgroups v1 use `crun`, which supports
  both cgroup versions. Rootless agents are out of scope: rootless containers
  need user namespaces with either runtime.
