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

Each cloud implements one trait in `crates/providers` (`demand-providers`):

```rust
#[async_trait]
pub trait ComputeProvider: Send + Sync {
    async fn verify(&self) -> Result<()>;                    // the key works in this region
    fn catalog(&self) -> &'static Catalog;                   // regions, machine types and their list prices
    async fn spot_rates(&self) -> Result<Vec<SpotRate>>;     // what spot costs now, per type and zone
    async fn create(&self, spec: &VmSpec) -> Result<Created>;
    async fn start(&self, vm: &VmHandle) -> Result<()>;
    async fn stop(&self, vm: &VmHandle) -> Result<()>;
    async fn delete(&self, vm: &VmHandle) -> Result<()>;     // a VM already gone is not an error
    async fn status(&self, vm: &VmHandle) -> Result<VmStatus>;
    async fn forget(&self) -> Result<()>;                    // deletes what the machines of the account shared
}
```

`VmSpec` carries the name, machine type, disk size, market (on-demand or
spot), the first-boot script and the Demand machine id. `VmHandle` carries the
cloud's id, the Demand machine id and the market. Errors are `Denied` (the key
or region is refused), `Quota`, `Capacity` (the cloud has no free machine),
`Reclaimed` (a spot machine only the cloud can start), `Gone`, `Unsupported`
and `Api`. A failed `create` leaves nothing behind that could bill.

A new cloud needs an adapter with a `Catalog`, a variant of `CloudProvider` in
`server/clouds/domain` and of `InterruptionNotice` in `server/machines/domain`,
its key in `clouds/application/{accounts,providers}.rs`, and in the UI a guide
(`components/clouds/guides.ts`), its key fields (`connect-form.tsx`) and texts;
the compiler points at each place.

Order of adapters: see [roadmap.md](../roadmap.md).

### AWS

`provider::aws::Aws` talks to EC2 with `aws-sdk-ec2` and a static key:

- `verify` calls `DescribeInstances`, which free-plan accounts may call; their
  organisation policy can deny `DescribeRegions` and every region but one.
- The image is the newest Canonical Ubuntu 24.04 for the type's architecture
  (`amd64` or `arm64`).
- Instances join the security group `demand-game-servers` in the default VPC,
  created on first use, which opens TCP and UDP 1024–65535. Demand adds a
  protocol's rule only when the group has none for it, so narrowed rules stay.
- The root disk is gp3 and is deleted with the instance; IMDSv2 is required;
  tags are `Name` and `demand:machine`.
- Offers: `t3.micro`–`t3.large`, `c7i-flex.large`, `m7i-flex.large`, `m7i-flex.xlarge`,
  `r7i.large`, `r7i.xlarge`, `t4g.small`–`t4g.large`.
- An account on the AWS free plan may create only some of them, up to 8 GB
  (`m7i-flex.large`), and hears so only when it tries. An automatic start then
  takes the next cheapest type that fits. The refused type is not offered for
  that account for an hour, so a later upgrade of the plan is noticed.

`AWS_ENDPOINT_URL_EC2` points the adapter at another endpoint, such as
LocalStack. The ignored test `crates/providers/tests/ec2.rs` creates, stops
and deletes a `t3.micro`:

```bash
DEMAND_TEST_AWS_KEY_ID=… DEMAND_TEST_AWS_SECRET=… DEMAND_TEST_AWS_REGION=eu-north-1 \
  cargo test -p demand-providers --test ec2 -- --ignored
```

### Google Compute Engine

`provider::gcp::Gcp` talks to the Compute Engine REST API v1 with a service
account's JSON key. The whole file is the account's sealed secret; its
address is shown to tell accounts apart. Demand signs a JWT with the key and
trades it for an access token at `oauth2.googleapis.com`; the token address in
the pasted file is ignored, so the file cannot send Demand elsewhere.

The project needs billing, the Compute Engine API enabled, the network named
`default`, and a service account with two roles:

| Role | For |
|---|---|
| Compute Instance Admin (v1), `roles/compute.instanceAdmin.v1` | machines and their disks |
| Compute Security Admin, `roles/compute.securityAdmin` | the firewall rule |

An organisation may forbid service account keys
(`iam.disableServiceAccountKeyCreation`); its administrator has to allow them
for the project.

- `verify` lists instances and reads the firewall rule, one call per role.
- An account has a region. A machine goes to the region's first zone with
  room: a zone that is out of machines, or does not have the type, is
  skipped. The zone is stored with the machine, whose id is `<zone>/<name>`.
- The image is the current one of the family `ubuntu-2404-lts-amd64` or
  `ubuntu-2404-lts-arm64`, on a `pd-balanced` disk deleted with the instance.
- The name is `demand-<machine id>`. The instance and its disk carry the labels
  `managed-by=demand` and `demand-machine=<machine id>`; instances get no
  service account.
- The firewall rule `demand-game-servers` opens TCP and UDP 1024–65535 to
  machines with the network tag of the same name. Demand creates it once and
  does not change it later, so a narrowed rule stays. Rules have no labels;
  the description names Demand. Removing the account deletes the rule when no
  machine of Demand's is left in the project. If Google refuses, the account
  is removed anyway and the log says that the rule may be left.
- Google runs a startup script at every boot, so the first-boot script is
  wrapped to run until it has succeeded once.
- When a creation fails or its answer is lost, Demand deletes the instance by
  its name in that zone, so nothing bills unseen.
- Offers: `e2-micro`–`e2-standard-4`, and the Arm types `t2a-standard-1` and
  `t2a-standard-2` where the region has them.

`GCP_ENDPOINT_URL` points the adapter at a fake, tokens included
(`<url>/token` and `<url>/compute/v1`).

**Not run against real Google Cloud yet.** The adapter was built from Google's
documentation and tested against a fake server
(`crates/providers/tests/gcp.rs`) only.

### Spot machines

A cloud machine is bought on demand (the default) or as spot: chosen in the
form of a new cloud machine, and for automatic servers in their placement
settings, where it applies to the next machine Demand creates. When the cloud
has no spot capacity the creation fails with its reason; Demand never falls
back to the dearer on-demand machine on its own.

On AWS every spot machine comes from a *persistent* spot request with the
interruption behaviour `stop`:

| | one-time request | persistent request, `stop` |
|---|---|---|
| Demand can stop and start it (sleep, wake) | no | yes |
| World on the disk after an interruption | lost with the instance | kept |
| After the instance is gone | the request ends | the request launches another one |

An automatic server may have the policy `sleep` too, so one-time requests fit
no case fully. The last row is the price, and it is handled so that nothing
bills unseen:

- The request carries the tag `demand:machine`. A delete first cancels every
  request with the machine's tag, reads them again for instances launched
  meanwhile, and then terminates those and the known instance. When the
  cancel fails, the machine stays in Demand and the delete can be repeated.
- A launch that fails cancels the request it may have left open.
- A spot machine deleted in the AWS console has its request cancelled when
  the Clouds page or the machine's page next sees it gone.
- After an interruption AWS starts the instance again on its own when it has
  room. Demand's own stop prevents that; when AWS was faster and starts the
  machine later, it goes back to sleep 30 seconds after its agent connects
  unless a server started. Until AWS has done so, Demand cannot start the
  machine and says why.

On Google Cloud a spot machine is an instance with the provisioning model
`SPOT`, the termination action `STOP` and a notice of 120 seconds. It is
stopped, started and deleted like any other, nothing relaunches it, and Demand
can start it again after an interruption when Google has room.

A narrow IAM policy needs `ec2:DescribeSpotPriceHistory`,
`ec2:DescribeSpotInstanceRequests`, `ec2:CancelSpotInstanceRequests` and
`ec2:CreateTags` for spot, and the first spot launch of an AWS account
creates the role `AWSServiceRoleForEC2Spot`. `AmazonEC2FullAccess` covers all
of it. On-demand machines use none of these calls.

What happens when the cloud takes a machine back is in
[lifecycle.md](lifecycle.md#spot-and-preemptible-vms).

**Not run against real AWS yet.** Spot was built from the EC2 documentation
and tested against a fake EC2 endpoint (`crates/providers/tests/aws_spot.rs`)
only. The error code `IncorrectSpotRequestState`, which Demand reads as "AWS
has to start it itself", is not in the EC2 documentation; if AWS answers with
another code, the start fails with AWS's own message.

### Cloud accounts and machines

The `clouds` module of the control plane (`server/clouds/`) stores accounts
and the machines it created:

- An account is a provider, a region, the public half of its key and the secret, sealed
  with AES-256-GCM under the master key (`MASTER_KEY`, or a key file created
  with mode 0600 at `MASTER_KEY_FILE`). Without a master key clouds are off.
  Changing the master key makes stored secrets unreadable.
- Creating a machine issues an enrolment token, creates the VM with a
  first-boot script and records the VM under the token's id, which becomes
  the machine id when the agent enrols. If creation fails, the token is revoked.
- The first-boot script installs Podman where neither it nor Docker is, downloads the agent
  from `AGENT_DOWNLOAD_URL`, runs `demand-agent join` and installs a systemd
  unit for `demand-agent run`.
- Removing the machine, or revoking its token before it enrols, deletes the VM.

### Sleep and wake

A cloud machine sleeps while no server runs on it:

- Starting a server on a sleeping machine starts the VM and queues the start
  command; the server shows *Waking machine*. The gateway hands queued
  commands to the agent after `Welcome`. Stop cancels a queued start.
- When the last server on a cloud machine stops or fails, the VM is stopped.
  Only its disk is billed while it sleeps.
- A server with the idle policy `release` does not leave its VM asleep: after
  a verified backup the VM and its disk are deleted
  ([lifecycle.md](lifecycle.md#on-demand)).

The control plane must be reachable from the cloud: the VM downloads the agent
from `APP_URL` and dials `GATEWAY_URL`.

### Prices and spending

The providers crate estimates prices: a cloud's `Catalog` gives the hourly
on-demand rate with the public address and the disk price per GB and month.
For AWS they come from a table of us-east-1 rates scaled by a regional factor.
A key for EC2 cannot read the Pricing API or the billing console, so these are
estimates, not the bill. Google's price API wants an API key of another kind
than a service account's, so its prices are a table too, per region and with
spot (`crates/providers/src/gcp/prices.rs`). `PRICED_ON` dates each table and
the forms show it.

AWS spot prices are asked from the cloud (`DescribeSpotPriceHistory`) and
kept for 10 minutes per account. Forms and quotes show the dearest zone of the
region, because AWS picks the zone at launch; the meter uses the zone the
machine landed in. When the price cannot be read, forms say so and the meter
counts the on-demand rate.

The meter (`cloud_usage`) records spans during which a machine or its disk is
billed, at the rate when the span opened: the disk from creation to deletion,
the machine while it runs. When a spot price has moved by more than 1 %, the
next look at the running machine ends the span and opens one at the new price. Demand opens and closes spans when it creates,
wakes, sleeps or deletes a machine, and follows the state the cloud reports
when the Clouds page loads, so starts and stops made in the cloud's console
count too. A metering failure is logged and never fails the power action.
Spans are opened under a lock, so a single control server does not count a
machine twice.

Owners enter the credits left on each account, as its billing console shows
them, and their expiry on the Clouds page (`cloud_budgets`). Saving starts a
new baseline: spending is subtracted from that moment, and the form shows
what is left. Expired credits count as none. The page shows the spend of the
last 7 and 30 days, the average per day since the first machine (at most 7
days back), the current hourly rate, and the credits left with the days they
last at this pace. The quote in the server forms uses the credits of the
account it picks and counts the disk, which bills while the machine sleeps.

### Credentials

Owners create a narrow IAM user or service account in their cloud and paste its key, following
the guide on the Connect page. Self-hosted keeps the master key in a file or an
environment variable; SaaS will keep a per-organisation data key sealed by a
KMS key (envelope encryption).

## Agent

`demand-agent` is a static Rust binary (musl, `amd64` and `arm64`) that:

- dials the agent gateway and keeps one gRPC stream open (built);
- reports the machine's hardware and usage (built);
- pulls egg images and runs install scripts and game containers (built, Docker and Podman);
- patches config files per `config.files` (built for `properties` and `file`);
- streams the console and takes commands (built);
- lists, reads, writes, renames and deletes a server's files on request, inside
  its data directory only (built);
- queries players and reports idle time;
- runs the save sequence, snapshots and restores;
- watches cloud preemption notices (built, spot machines only).

It does not reuse Wings: Wings needs inbound HTTPS from the panel and the
browser, which fails behind NAT, and its footprint does not fit a 1 GB
machine. See [ADR 0003](../adr/0003-own-agent.md).

### Container runtimes

The agent uses the Docker or the Podman of the machine, through the socket where either answers Docker's requests
(`crates/agent/src/servers/docker/`):

| Program | Socket | Where |
|---|---|---|
| Docker | `/var/run/docker.sock` | machines that have it already, such as Unraid, TrueNAS and CasaOS |
| Podman 3.4 or newer | `/run/podman/podman.sock` of `podman.socket` | the default on new cloud machines and where neither is installed |

With both on one machine it takes Docker, unless only Podman has servers running or the owner chose with `--engine`
(`DEMAND_AGENT_ENGINE`; [how to change it](../deployment.md#from-docker-to-podman)). It chooses once, when it starts, and
the machine's page shows the choice. The files of a server are a plain folder either way, so servers move between
Docker and Podman machines like any others. On a machine with neither a start fails and asks to install one. See
[ADR 0010](../adr/0010-podman-beside-docker.md).

### Running servers

The control plane sends `StartServer`, `StopServer` and `RemoveServer` down the
session; the agent answers each change of phase with a `ServerStatus`
(`INSTALLING`, `STARTING`, `ONLINE`, `STOPPING`, `OFFLINE`, `FAILED`,
`REMOVED`). `StartServer` carries a `ServerSpec` built by
`servers/application/launch.rs`: image, rendered start command, environment
(the server's variables plus `SERVER_MEMORY`, `SERVER_IP`, `SERVER_PORT`,
`P_SERVER_UUID`, `TZ`), memory, port, the stop command or `^SIGNAL`, the
`done` lines, the installer, the config patches and the player query
(`PLAYER_QUERY_MINECRAFT_SLP` for Minecraft Java eggs, unspecified otherwise).

The agent (`crates/agent/src/servers`) keeps each server's files in
`<data-dir>/servers/<id>` and follows the Pterodactyl conventions, so egg
images work unchanged:

| Step | What happens |
|---|---|
| Install, first start only | container `demand-install-<id>` runs the egg's script as root with the files at `/mnt/server` and the script at `/mnt/install/install.sh`; success writes `<id>.installed` |
| Patch | the egg's [config files](games.md#what-demand-takes-from-an-egg) are patched before every start |
| Start | container `demand-<id>` runs as uid 988, named `container` in a mounted `/etc/passwd`, with the files at `/home/container`, an empty `/tmp` in memory (up to 512 MiB, counted in the server's memory), `STARTUP` in its environment, memory and swap capped at the server's memory plus headroom ([Memory sizing](games.md#memory-sizing)), 512 pids, and the server's port and the game's [other ports](servers.md#ports) published on TCP and UDP |
| Online | a console line contains one of the egg's `done` strings |
| Stop | the stop command is written to the console, or the signal is sent; after 60 seconds the container is killed |
| Exit | code 0 or an asked stop is `OFFLINE`; anything else is `FAILED` with the code and the last console line |
| Players | while `ONLINE` with a player query, a Server List Ping to `127.0.0.1:<port>` every 30 s ([`craftping`](https://crates.io/crates/craftping)), sent as `PlayerCount`; the query is kept in the `demand.players` label, so adopted containers are counted too |
| Load | the engine's statistics of every running container every 3 s, sent together as `ServerUsages`: rates since the previous sample, memory without the file cache. Podman's figure already leaves the cache out. Disk traffic is absent where the kernel does not count it by container. The size of the files is measured every minute, or less often when that takes over 3 s |

The agent is the source of truth: on start it adopts containers labelled
`demand.server`, and after every `Welcome` it sends the phase of every server
it knows. The control plane keeps phases in memory per session, so a machine
that drops shows its servers as "Machine offline".

### Limits

Each game container gets a cgroup with the server's memory and CPU limits and
the egg's `pid_limit`. The agent reserves its own memory budget before
computing `SERVER_MEMORY`.

### Own machines for automatic placement

An enrolled machine that is not a cloud machine can be offered to automatic
placement: machine page → Automatic placement, on by default. Automatic
servers then use it before any cloud, at price 0, when it is online, the
server's port and the bridge ports on it are free, and it has room:

```
free     = total memory − overhead − container limits of the other servers placed there
free now = total memory − overhead − container limits of the servers running there
overhead = memory used − memory of the servers running there (at least 192 MiB)
```

`total` and `used` come from the latest heartbeat; without one the overhead is
taken as 512 MiB, 448 with Podman. A machine with room beside every server placed on it (`free`)
wins; without one, a machine with room beside those running now (`free now`).
Several are ordered by most free memory, then by id, so the choice is the same every time. The quote under the server
forms shows "Your machine X, free" when one fits, and no cloud machine is
created while one fits. Own machines are never deleted by Demand: a released
server's files are removed after its verified backup and the machine stays.

What fits in 1 GB: a 1 GB VPS with Linux, Podman and the agent uses about
350 MiB, leaving about 600 MiB, and some 40 MiB less with Docker. A 512 MiB server fits: a small Paper server
for a few friends with few plugins, Terraria, or a similar light game. With the
control plane on the same host (about 300 MiB more), nothing fits; use the
host as panel and bridge only.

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
| `Welcome` | gateway → agent | answer to `Hello`, with the heartbeat interval (30 s) and, on spot machines, which metadata service to watch |
| `Preempted` | agent → gateway | the cloud announced that it takes this spot machine back |
| `Heartbeat` | agent → gateway | available memory and disk, load per CPU, CPU share since the last heartbeat, and the eight busiest programs (processes grouped by name, with CPU share, memory and count) |

The gateway closes a session after three missed heartbeats and keeps HTTP/2
keepalives every 30 s. Online state and the latest heartbeat live in memory;
the database keeps the reported facts and the last connect or disconnect. The
agent reconnects with backoff from 1 s to 20 s and exits when the gateway
answers that the machine was removed.

For the first 20 s after the panel's start the gateway turns away a machine seen
at the address of the container's own gateway, unless it runs beside the panel.
Docker's proxy hides the real address of connections begun while the container was
replaced, and bridges and DNS records would get the wrong one.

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
