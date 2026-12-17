# Compute

The `compute` domain knows where games can run: registered machines and cloud
accounts. The `demand-agent` on each machine runs the games.

## Capacity kinds

| Kind | Example | Who pays | Machine lifetime |
|---|---|---|---|
| Cloud account | GCP, Azure, AWS, Yandex Cloud, Oracle, Hetzner, DigitalOcean, Selectel | the owner, often from credits | created per session or kept stopped |
| Own machine | home PC, NAS, VPS the owner already rents | the owner | permanent |
| Rented through Demand (SaaS) | turtle.ac nodes | Demand bills the owner per hour | permanent, shared |

## Provider adapters

Each cloud implements one trait in `crates/providers`:

```rust
#[async_trait]
pub trait ComputeProvider: Send + Sync {
    async fn offers(&self, need: &MachineNeed) -> Result<Vec<Offer>>;   // types, regions, prices
    async fn create(&self, spec: &VmSpec) -> Result<VmHandle>;          // with cloud-init
    async fn start(&self, vm: &VmHandle) -> Result<()>;
    async fn stop(&self, vm: &VmHandle) -> Result<()>;
    async fn delete(&self, vm: &VmHandle) -> Result<()>;
    async fn status(&self, vm: &VmHandle) -> Result<VmStatus>;
}
```

`VmSpec` carries the machine type, region, disk, spot flag and the cloud-init
script that installs the agent with a one-time enrolment token. Prices come
from the provider's pricing API where one exists, and from a maintained table
otherwise.

Order of adapters: see [roadmap.md](../roadmap.md).

### Credentials

Owners create a narrow role in their cloud and paste its key, following a
per-provider guide. Keys are encrypted with a per-organisation data key, which
is encrypted with the instance master key (envelope encryption). Self-hosted
keeps the master key in a file or an environment variable; SaaS keeps it in a
KMS.

## Agent

`demand-agent` is a static Rust binary (musl, `amd64` and `arm64`) that:

- dials the agent gateway and keeps one gRPC stream open;
- pulls egg images and runs install scripts and game containers;
- patches config files per `config.files`;
- streams the console and files while someone watches;
- queries players and reports idle time;
- runs the save sequence, snapshots and restores;
- watches cloud preemption notices.

It does not reuse Wings: Wings needs inbound HTTPS from the panel and the
browser, which fails behind NAT, and its footprint does not fit a 1 GB
machine. See [ADR 0003](../adr/0003-own-agent.md).

### Container runtimes

The agent picks a runtime at start:

| Condition | Runtime | Resident processes |
|---|---|---|
| `/var/run/docker.sock` is reachable | Docker, through `bollard` | Docker is already there (Unraid, TrueNAS, CasaOS) |
| cgroups v2 available, agent runs as root | built-in: `oci-client` pulls, `libcontainer` (youki) runs | the agent only |
| cgroups v1 only | `crun` as an external OCI runtime | the agent only |

Both paths run the same egg image with the same mounts, environment and
limits. See [ADR 0004](../adr/0004-daemonless-runtime.md).

### Limits

Each game container gets a cgroup with the server's memory and CPU limits and
the egg's `pid_limit`. The agent reserves its own memory budget before
computing `SERVER_MEMORY`.

### Enrolment

1. The control plane issues a one-time token bound to an organisation and a
   machine name.
2. The agent starts with the token, generates a key pair and sends its public
   key.
3. The control plane stores the key; later connections use mutual TLS.

For cloud VMs the token travels in cloud-init user data and expires after
first use or after 30 minutes.
