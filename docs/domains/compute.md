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

- dials the agent gateway and keeps one gRPC stream open (built);
- reports the machine's hardware and usage (built);
- pulls egg images and runs install scripts and game containers (built, Docker);
- patches config files per `config.files` (built for `properties` and `file`);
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
limits. See [ADR 0004](../adr/0004-daemonless-runtime.md). Only the Docker
runtime is built so far: on a machine without Docker a start fails with
"this machine has no container runtime yet".

### Running servers

The control plane sends `StartServer`, `StopServer` and `RemoveServer` down the
session; the agent answers each change of phase with a `ServerStatus`
(`INSTALLING`, `STARTING`, `ONLINE`, `STOPPING`, `OFFLINE`, `FAILED`,
`REMOVED`). `StartServer` carries a `ServerSpec` built by
`servers/application/launch.rs`: image, rendered start command, environment
(the server's variables plus `SERVER_MEMORY`, `SERVER_IP`, `SERVER_PORT`,
`P_SERVER_UUID`, `TZ`), memory, port, the stop command or `^SIGNAL`, the
`done` lines, the installer and the config patches.

The agent (`crates/agent/src/servers`) keeps each server's files in
`<data-dir>/servers/<id>` and follows the Pterodactyl conventions, so egg
images work unchanged:

| Step | What happens |
|---|---|
| Install, first start only | container `demand-install-<id>` runs the egg's script as root with the files at `/mnt/server` and the script at `/mnt/install/install.sh`; success writes `<id>.installed` |
| Patch | `properties` and `file` patches are applied before every start; `yaml`, `json`, `ini` and `xml` are skipped for now |
| Start | container `demand-<id>` runs as uid 988 with the files at `/home/container`, `STARTUP` in its environment, memory and swap capped at the server's memory, 512 pids, and the port published on TCP and UDP |
| Online | a console line contains one of the egg's `done` strings |
| Stop | the stop command is written to the console, or the signal is sent; after 60 seconds the container is killed |
| Exit | code 0 or an asked stop is `OFFLINE`; anything else is `FAILED` with the code and the last console line |

The agent is the source of truth: on start it adopts containers labelled
`demand.server`, and after every `Welcome` it sends the phase of every server
it knows. The control plane keeps phases in memory per session, so a machine
that drops shows its servers as "Machine offline".

### Limits

Each game container gets a cgroup with the server's memory and CPU limits and
the egg's `pid_limit`. The agent reserves its own memory budget before
computing `SERVER_MEMORY`.

### Enrolment

Implemented in `crates/control/server/machines` and `crates/agent`.

1. On **Machines → Add machine** the owner names the machine and gets a
   command, shown once:
   `demand-agent join https://host:8443 dmd1_<secret>_<ca-sha256>`.
   The token works once and expires after one hour; only the SHA-256 of the
   secret is stored. Unused tokens are listed on the Machines page and can be
   revoked.
2. `join` generates an ECDSA P-256 key, connects to the gateway and trusts it
   only if the certificate chain contains the CA whose SHA-256 the token
   carries. It sends the secret and a certificate request (`Enrol`).
3. The gateway spends the token and returns a client certificate for the
   machine id, signed by the instance's CA, with the CA itself. The agent saves
   both, with its key (mode `0600`), in `/var/lib/demand-agent`.
4. `demand-agent run` opens `Connect` with the client certificate. The
   gateway finds the machine by the certificate's SHA-256, so removing a
   machine revokes the certificate at once.

The gateway's CA is created on first start and stored in the
`gateway_authority` table. The server certificate is issued again at every
start and always names `demand-gateway`: agents check the name against their
pinned CA, not against the address they dial, so a home server reached by IP
address needs no public certificate.

For cloud VMs the same command will travel in cloud-init user data.

### Session

| Message | Direction | When |
|---|---|---|
| `Hello` | agent → gateway | first message: host name, OS and its os-release id, kernel, architecture, CPUs, memory, disk, boot time, runtime, agent version |
| `Welcome` | gateway → agent | answer to `Hello`, with the heartbeat interval (30 s) |
| `Heartbeat` | agent → gateway | available memory and disk, load per CPU, CPU share since the last heartbeat, and the eight busiest programs (processes grouped by name, with CPU share, memory and count) |

The gateway closes a session after three missed heartbeats and keeps HTTP/2
keepalives every 30 s. Online state and the latest heartbeat live in memory;
the database keeps the reported facts and the last connect or disconnect. The
agent reconnects with backoff from 1 s to 60 s and exits when the gateway
answers that the machine was removed.

### Usage history

Each heartbeat feeds two open periods per machine, kept in memory: a minute and
a half hour. When a period ends, its average CPU and memory, their peaks and
the last disk use go to `machine_samples`; open periods are also saved when the
agent disconnects. Minute points are kept for a day and half-hour points for
31 days, so a machine keeps under 3,000 rows; an hourly task deletes older
points. The console reads 1 h, 6 h and 24 h from minute points and 7 d and 30 d
from half-hour points, merged to at most a few hundred points per chart.

The busiest programs are not stored: the console shows those of the last
heartbeat.

Measured on 2026-12-17: the release agent is 3.5 MB and uses 5.3 MB RSS while
connected, process list included.
