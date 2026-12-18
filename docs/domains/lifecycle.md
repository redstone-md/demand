# Lifecycle

The `lifecycle` domain moves servers between states. It owns the reconciler,
the scheduler and the job queue.

## Implemented now

| Part | Where | State |
|---|---|---|
| Start, stop, kill from the UI | `servers` | done; phases come from the agent and live in memory |
| Waking and sleeping cloud machines | `clouds/application/waker.rs` | done: a start wakes the VM, the last stop puts it to sleep (`warm`) |
| Sleep on idle | `lifecycle` (`crates/control/server/lifecycle`) | done for eggs with a player query, see below |
| `Idle`, `Saving`, `Snapshotting`, `Archived` states, reconciler, job queue, scheduler | — | planned |

The phases the UI shows today are the agent's: `Offline`, `Installing`,
`Starting`, `Online`, `Stopping`, `Failed`, plus `Waking` while a cloud
machine starts. The diagram below is the target.

## States

```mermaid
stateDiagram-v2
    [*] --> Archived
    Archived --> Provisioning: start
    Provisioning --> Restoring: machine ready
    Restoring --> Installing: first start
    Restoring --> Starting: data restored
    Installing --> Starting
    Starting --> Online: config.startup.done seen
    Online --> Idle: no players
    Idle --> Online: player joins
    Idle --> Saving: idle_after, stop, schedule, budget, swap
    Online --> Saving: stop, schedule, budget, swap
    Saving --> Snapshotting: save commands done, process exited
    Snapshotting --> Deprovisioning: snapshot verified
    Deprovisioning --> Archived
    Online --> Preempted: spot VM reclaimed
    Preempted --> Saving
```

| State | Machine | Cost on cloud |
|---|---|---|
| `Archived`, cold | none | storage only |
| `Archived`, warm | stopped VM, disk kept | disk only |
| `Provisioning` → `Snapshotting` | running | VM per hour |

On fixed machines `Provisioning` and `Deprovisioning` are no-ops, and
`Restoring` is skipped when the data is still on the disk.

## Sleep modes

| Mode | Between sessions | Start time | Use |
|---|---|---|---|
| `cold` | VM deleted, data in storage | VM creation + restore | stretching cloud credits |
| `warm` | VM stopped, disk kept | VM start | faster starts, small disk cost |
| `resident` | process stopped, data on disk | seconds | fixed machines |

Start times are measured per provider and shown in the UI. They are not
promised before they are measured.

## Reconciler

Each server has a desired state (`running` or `archived`) and an observed
state reported by its agent and its provider. A background task compares
them and enqueues the next step. Every step is idempotent, so a crash or a
restart resumes from the observed state.

Jobs are rows in the database, claimed with `SELECT … FOR UPDATE SKIP LOCKED`
on PostgreSQL and a single worker on SQLite.

## Scheduler

The scheduler decides where and whether a server starts:

1. Check permissions, budget and schedule.
2. Check the library's capacity; swap an idle server or refuse
   ([servers.md](servers.md#admission-on-start)).
3. Pick capacity: the library's machine, or a cloud offer that fits the
   server's `machine` requirements at the lowest price in the chosen regions.
4. Enqueue the steps.

## Triggers

| Trigger | Starts | Stops |
|---|---|---|
| UI button, API | yes | yes |
| Player connects to the edge | yes, for eggs with a wake handler | no |
| Discord bot, share link | yes, within the owner's limits | no |
| No players for `idle_after` | no | yes (done) |
| `max_session`, schedule window end | no | yes |
| Budget limit reached | no | yes, all servers of the budget |
| Spot preemption notice | no | yes, save and snapshot first |
| Swap in a library | yes | yes, the idle server |

## Sleep on idle

Each server has `idle_after`, minutes without players (default 10, 0 never).
The agent counts players of online servers every 30 s and sends a
`PlayerCount`; `lifecycle` looks at every online server every 15 s:

| Seen | Clock |
|---|---|
| not `Online` (installing, starting, stopping) | off |
| `Online`, count unknown or older than 90 s | off |
| `Online`, 1 or more players | off |
| `Online`, 0 players | starts at the first such look, keeps running |
| clock older than `idle_after` | stop, as the Stop button; the console says who and why |

The clock lives in memory. A restart of the control plane, a reconnect of the
agent or a lost count starts it again, so a server can stop late but never
early. The decision is a pure function, `lifecycle::domain::judge`.

Player queries the agent runs today:

| Egg | Query |
|---|---|
| Minecraft Java: `server.properties` patched and a Java image or the `eula` / `java_version` feature | Server List Ping on `127.0.0.1` and the server's port |
| anything else | none: count unknown, never stops for being empty |

The overlay's `players` key and the other protocols in
[games.md](games.md#player-query-protocols) are planned; `log-regex` needs
the overlay, which is not implemented yet. The stop sends the egg's stop
command; the overlay's `save` commands and the snapshot come with the
sequence below.

## Saving before stop

1. Send the overlay's `save` commands to the console, then `config.stop`.
2. Wait for the process to exit, up to a grace period (default 60 s), then
   send `SIGKILL`.
3. Snapshot the data directory ([storage.md](storage.md)).
4. Verify the snapshot, then delete or stop the VM.

A VM is never deleted before its data is in a verified snapshot.

Implemented so far: when a server with a storage target stops, by the owner or
after `idle_after` without players, the control plane queues a snapshot once
the agent reports it offline. The machine is held awake and cannot be deleted
until the job ends, and the server cannot start while it runs. Restore before start is not wired in yet.

## Spot and preemptible VMs

Spot VMs cost less and may be reclaimed by the cloud. The agent watches the
provider's preemption notice (GCP metadata, AWS instance metadata, Azure
scheduled events) and runs the save sequence. When the notice comes too late
for a full snapshot, the previous snapshot stays the restore point and the UI
says how old it is.

A server's first session on a spot VM has no previous snapshot. For it the
agent snapshots right after install finishes, and `snapshot_every` defaults to
30 minutes on spot VMs for eggs with `online_snapshot`. For other eggs a
preemption before the first stop loses the progress of that session; the UI
says so before the owner picks a spot VM.
