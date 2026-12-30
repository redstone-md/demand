# Lifecycle

The `lifecycle` domain moves servers between states. It owns the reconciler,
the scheduler and the job queue.

## Implemented now

| Part | Where | State |
|---|---|---|
| Start, stop, kill from the UI | `servers` | done; phases come from the agent and live in memory |
| Waking and sleeping cloud machines | `clouds/application/waker.rs` | done: a start wakes the VM, the last stop puts it to sleep (`warm`) |
| Sleep on idle | `lifecycle` (`crates/control/server/lifecycle`) | done for games with a player query, see below |
| On demand: release on idle, wake on connect or Start | `lifecycle/application/ondemand` | done, see [On demand](#on-demand) |
| Restart after a crash | `lifecycle/application/restart.rs` | done, off by default, see [Crashes](#crashes) |
| The Restart button | `lifecycle/application/again.rs` | done, see [servers.md](servers.md) |
| Making room: putting an empty server to sleep for another | `room` | done, see [servers.md](servers.md#admission-on-start) |
| Finishing what a restart of the panel cut short | `jobs` | done, see [Jobs that survive a restart](#jobs-that-survive-a-restart) |
| Reconciler, scheduler | — | planned |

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
2. Check the machine's memory and the server's limit; put an empty server to sleep or refuse
   ([servers.md](servers.md#admission-on-start)).
3. Pick capacity: an own machine, or a cloud offer that fits the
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
| Making room for another server | yes | yes, the idle server (done) |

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

What wakes the server again is the owner, or a player's join when a bridge waits
for players. On the owner's own machine that is one switch, **Start when a
player joins** ([bridges.md](bridges.md#start-when-a-player-joins)); the
overview warns when a server sleeps and nothing can wake it. A join while the
server stops or its world is backed up starts it right after.

Player queries the agent runs today:

| Egg | Query |
|---|---|
| Minecraft Java: `server.properties` patched and a Java image or the `eula` / `java_version` feature | Server List Ping on `127.0.0.1` and the server's port |
| Minecraft Bedrock | RakNet unconnected ping on the server's port |
| Steam games in the table of [games.md](games.md#player-query-protocols) | A2S on the game's query port |
| Palworld, Satisfactory, ARK: Survival Ascended, TeamSpeak 3, Mumble | the game's own API, RCON, ServerQuery or ping, inside the container |
| Factorio, Terraria, tModLoader, TShock, Don't Starve Together | a command on the server's console |
| anything else | none: count unknown, never stops for being empty |

How sure each of them is: [games.md](games.md#how-sure-each-count-is).

A failed query sends nothing, so the count goes stale and the clock stops; it
is never reported as 0. What else keeps a server with players on it awake:

| Risk | Guard |
|---|---|
| A wrong query port that belongs to another, empty server | UDP queries go to the container's own address, where only this game answers |
| A SourceTV relay on the query port, with spectators instead of players | its answer is refused |
| More than 255 players in A2S's one-byte count | the `cp` keyword Rust sends is read too; the larger number wins |
| Bots | subtracted, since Steam counts them as players |
| Chat that looks like the console's answer | an answer is a whole line, and two that differ are no count |
| An answer cut short or in another language | refused; only the game's own words for nobody mean 0 |
| A Bedrock server name with a bare `;` that shifts the fields | the answer is refused |

`Hello.player_queries` tells the control plane which queries an agent runs. An
agent from before it counts only Minecraft Java; the Players tab says so.

The overlay's `players` key is planned. The stop sends the egg's stop
command; the overlay's `save` commands and the snapshot come with the
sequence below.

## Crashes

A crash is an end nobody asked for: the process exits without a Stop, or
exits before the game was ready, even with code 0. A server that ends itself
with code 0 while online, such as after `stop` typed in the console, is
stopped, not crashed. A failed installer and a container Docker refused to
start are reported the same way.

The agent sends a `ServerCrash`: the stage (install, start, run), exit code,
whether the kernel killed the process for its memory, time, uptime and the
last 40 console lines. It keeps the last crash of each server and sends it
again when it reconnects; the panel knows it by its time and stores it once.
`crashes` keeps the newest 5 per server and reads the reason from them
([servers.md](servers.md#crashes)).

A start that a mod broke may go on without it, see [modpacks.md](modpacks.md#mods-that-break-the-start).

### Restart after a crash

A server's setting, off by default. The rules are the pure function
`lifecycle::domain::next_restart`:

| Step | Rule |
|---|---|
| Which crashes | a server that failed to start or crashed while running; not a failed install |
| When | 10 seconds after the crash, or once the backup after it ends |
| How often | 3 times in 10 minutes; the next crash leaves it stopped, and the page and console say so |
| Room | only what is free: no other server stops for it. Without room it stays stopped and the notice says so |
| What cancels it | Start, Stop or Kill, a changed setting that turns it off, a release, deletion |

The order after a crash is always the backup, then the restart: a snapshot
needs a stopped server. When the backup fails, the server still restarts,
since keeping it down would not save the files either; the Backups tab shows
the failed job. The machine is held awake from the crash to the restart.

A pending restart survives a restart of the panel; the count of earlier ones
starts again. After a crash that happened while the agent was disconnected the
server stays stopped and only the reason is shown.

## Jobs that survive a restart

Work that takes a while has a row in `server_jobs` from its start to its end,
whether it ends well or not. What is still there when the panel starts was cut
short, and the `jobs` module finishes it:

| Job | After the restart |
|---|---|
| Restart button, restart after a crash | the server starts once it is down and its backup is done |
| Start that waits for other servers to stop | asked for again, so room is made for it as it is now |
| Wake on another or a new machine | started again; the world is restored or copied first |
| Knock during a stop, a backup or a release | counts as a new knock |
| Backup, also one made by hand | taken again, once the agent has finished the one it was at |
| Release of an idle server | goes on, unless the server runs again |

Each server waits up to 90 s for its machine to connect. A start acts for the
person who asked, with the access they have now. It is dropped when they are
gone, when it is over an hour old (a knock: 15 minutes), and by any power button
pressed since. When a restart was asked for and the server never went down, it is
not restarted again.

Not covered: a restore, which the agent ends on its own; a change of the save,
after which the server may stay stopped; plugin and modpack installs.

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
until the job ends, and the server cannot start while it runs. A crash is
backed up the same way, with the snapshot marked. A server whose
idle policy is `release` goes further: see [On demand](#on-demand).

## Spot and preemptible VMs

Spot VMs cost less, and the cloud may take them back at about two minutes'
notice. How Demand buys them is in [compute.md](compute.md#spot-machines).

1. `Welcome` tells the agent of a spot machine which metadata service to
   watch; on every other machine nothing is polled. The agent asks AWS's IMDSv2
   for `spot/instance-action`, or Google's metadata server for
   `instance/preempted`, every 5 seconds and sends `Preempted`, again after a
   reconnect.
2. The control plane records the time, writes a line in the console of every
   running server and stops them all at once with their stop command. A
   server with a storage target is backed up; one with the policy `release` is
   released.
3. When the last backup ends, the machine is put to sleep, unless the cloud
   stopped it first. The page of the server and of the machine say that the
   cloud took the machine back, until its next start.

Two minutes are enough for a clean stop, not always for a backup. The disk
stays with the stopped machine, so a backup cut off by the cloud loses
nothing: the next start continues from the disk, and a release that did not
finish keeps the machine.

An agent from before this feature does not watch: its servers are cut off as
in a power loss. The machine's page says so; update the agent.

Snapshots during play (`snapshot_every`) are not implemented.

## On demand

An automatic server with a backup target can live without a machine between
sessions. Its machine exists only while someone plays; between sessions the
world is in the backup target and nothing is billed but the storage, which is
free on a consumer drive.

### Idle policy

Each server has an idle policy, set in its settings under Sleep:

| Policy | After `idle_after` without players | Default for |
|---|---|---|
| `sleep`, "Keep the disk" | stop; a cloud machine sleeps (`warm`), its disk is billed | servers on an own or a chosen machine, or without a backup target |
| `release`, "Start from the backup" | stop, back up, verify, then delete the cloud machine and its disk (`cold`) | automatic servers with a backup target that run in a cloud |

`release` is refused without a backup target, with a folder on the cloud machine as the target, and for a server on a chosen
machine, whose start does not place it again; a server whose target is
removed, or that moves to a chosen machine, falls back to `sleep`. A released
server moved to a chosen machine is marked `restore_pending`, so its next
start restores the backup there before the game runs. The Stop button follows the
policy on a cloud machine made for the server alone: with `release` it backs the server up and deletes the machine
too, or its disk would be billed until the next game. On an own machine, and with Kill, the files stay where they are.

### Release

1. Hold the machine so nothing deletes it mid-way.
2. Stop the server, as the idle stop does (up to 5 minutes).
3. Back up and wait for the job, including its verify stage. When the
   after-stop snapshot is already running, release waits for that job instead
   of starting a second one.
   A snapshot that began while the server still ran does not hold its last
   state, so another one follows.
4. Check that the server is still stopped and that no file changed since the
   backup; otherwise the machine is kept. The panel refuses changes of the
   server's files from the start of the release to its end. On a cloud machine Demand created for this server, with no
   other server on it: delete the VM with its disk. Otherwise (an own machine,
   or a cloud machine another server uses): remove the server's files, the
   machine stays. Own machines are never deleted.
5. Clear the server's machine, so the next start places it again.

The backup first waits for file changes already under way, such as a download, and
the backup storage cannot be changed until the release ends. The machine stays if
the last backup misses a change or the storage would be deleted with it.

Each step is written to the server's console as a `release` event and shown,
timed, in the On demand tile of the server page. If the backup fails (drive
full, token refused, network), nothing is deleted: the machine is kept and
sleeps like `sleep`, and the tile and console say why. Before the backup,
the target's free space is checked as for any backup
([storage.md](storage.md#space)); a backup that would not fit is refused and
the machine is kept.

### Wake

An automatic server that cannot start where it last ran is placed first; one
that can simply starts ([Where a server starts](#where-a-server-starts)).
Anyone who may start the server, and a knock on its bridge, may use the owner's
own machines. Creating a cloud machine is billed to the owner, so only the
owner, someone managing their clouds, or a bridge with **Create a machine when
a player connects** on does that; the toggle is off by default
([bridges.md](bridges.md#wake-on-connect)).

1. **Preparing the machine.** Place the server: one of the owner's own machines
   offered for automatic placement with room for it, at price 0; otherwise the cheapest machine type across the owner's
   cloud accounts that the budget allows. Clouds whose entered credits are used
   up or expired are skipped; with none left the wake is refused. A cloud
   machine is never created while an own machine fits. Then wait for the
   agent to connect (up to 15 minutes).
2. **Restoring the backup.** If the target holds a snapshot, restore the
   latest one and wait for it (the drive token is fresh, see below). A server
   that never had a snapshot skips this and installs on first start. A server
   that moved from another own machine has its files there removed only now.
3. **Installing**, **Starting**, **Online**: the usual start, followed until
   the agent reports `Online` (up to 20 minutes).

One wake runs per server: a second knock or click while one is in flight is
answered "already being started". While a release of the server runs, every
start is refused: the Start button, a bridge knock and a wake. Placements of
one owner run one at a time, so two wakes never count the same free memory on
an own machine. Nothing restores into a machine whose agent has not
connected, and the wake holds the machine awake from boot until the agent
reports the start, so the end of the restore job does not put it to sleep.
If placement, boot or restore fails, or the agent never reports the start,
the machine just created is deleted (an own machine is only unassigned, a
machine that was already the server's sleeps), a server that was moving is back
on the machine it was leaving, and the error is shown.

A server kept [only in the cloud](servers.md#automatic-placement) skips the own machines, and whoever may start it
creates its machine.

The planner is provider-agnostic: it compares quotes from every connected
cloud adapter, so another provider joins without changes here.

### Where a server starts

An automatic server remembers the machine it last ran on and starts there again
whenever it can:

| Its last machine | What Start does |
|---|---|
| a cloud machine | wakes it |
| own, online, with room | starts there, without a restore |
| own, online, but servers running there leave no room | [moves](moves.md) it to an own machine with room; without one, puts empty servers to sleep |
| own, offline, and a copy or backup holds everything | goes on from it on another machine |
| own, offline, with an older copy or backup | [asks the owner](moves.md#when-the-machine-is-gone) |
| own, offline, without either | refuses and names the machine to connect |
| none yet, or deleted | places it and restores the latest backup, if any |

There is room when the memory limits of the servers that run there now, plus
512 MiB for the system (448 with Podman), leave the server's own limit free. Machines without Docker or Podman,
and ARM ones for games that [do not run there](games.md#arm-machines), are skipped. A server alone on
its machine always starts. A move goes to an own machine with room. When there
is none, empty servers go to sleep ([servers.md](servers.md#admission-on-start)),
and only when that does not help either a cloud machine is created. With nothing
left, the start is refused with who holds the memory or what to add. The server's port has to be free on the new machine; when only
the port stands in the way, the refusal says so. A new server is offered a port
that none of the owner's servers or bridges uses, so this is rare.

"Holds everything" is the `saved` mark of `server_backups`. A verified snapshot
of a stopped server, or restoring the latest one, sets it, unless something
changed meanwhile. A start, a
change in Files, a restore of an older snapshot and a new backup target clear
it. So an older world never silently replaces a newer one that is only on the
offline machine.

### Wake time and cost

| Stage | Typical | Dominated by |
|---|---|---|
| Preparing the machine | 1–3 min in a cloud, none on an own machine | the cloud's VM boot and the agent download |
| Moving the world | a second to a few minutes | the slower machine's connection; only changed files are sent |
| Restoring the backup | seconds to many minutes | the download from the drive: about 1 min per GB at 150 Mbit/s |
| Installing, Starting | 0.5–2 min | the game; a restored server skips its installer |

On a cloud machine the wake time is mostly the download from the drive, so a
small world wakes in about 3 minutes and a 5 GB one in about 8. The tile shows
the measured time of every stage, and the bridge tells Minecraft players
how long it still takes, using the last wake of that server (5 minutes before
the first one). Other games get their connection dropped while
more than a minute is left; the client retries.

| Between sessions | Cost |
|---|---|
| `release` | nothing at the cloud; the snapshot on the drive |
| `sleep` on a cloud machine | the stopped VM's disk, about $1.3 a month for 16 GB on AWS gp3 |
| own machine | nothing extra |

### Failure modes

| What fails | What happens |
|---|---|
| Backup during release (quota, token, network, verify) | machine kept and sleeps, error in console and tile; next idle stop retries |
| Cloud delete during release | retried up to 10 times while the hold drains; then the error is shown and the machine stays in Clouds |
| No own machine fits and no cloud quote is affordable | wake refused with the reason; the bridge keeps answering "sleeping" |
| VM never connects, restore fails | the new machine is deleted, the server stays without a machine or goes back to the own machine it was leaving, error shown |
| The machine a server moved away from was offline | when it is back, its files are dropped, or set aside if they are newer than what the server went on from |
| The agent reports nothing within 2 minutes of the start | the wake fails with "did not report the server starting" instead of waiting 20 minutes; the machine stays assigned |
| Minecraft EULA not accepted | the wake is refused before any machine is created |
| Control plane stops between creating a cloud machine and storing it on the server | the VM is left with no server pointing at it and is billed; it shows on the Clouds page, delete it there |
| Control plane restarts mid-wake or mid-release | the stages so far are forgotten; the work goes on, see [Jobs that survive a restart](#jobs-that-survive-a-restart). A wake leaves its machine marked `restore_pending`, so the world is restored before the server starts, never an empty one started |
| Drive token expires during a long job | the job fails as above; see [storage.md](storage.md#cloud-drives) |

### Walkthrough: a $2 VPS, Google Drive and AWS credits

1. **Panel.** A 1 GB VPS runs the control plane with Docker Compose
   ([deployment.md](../deployment.md#docker-compose)). Set `APP_URL` and
   `GATEWAY_URL` to the VPS's public name: cloud VMs download the agent from
   `APP_URL` and dial the gateway.
2. **Bridge on the same host.** Run an agent on the VPS with the host's
   network, not the Compose `agent` profile (that container publishes no
   bridge ports): see
   [deployment.md](../deployment.md#games-on-the-panels-machine). Open the
   game port and 8444 in the VPS's firewall. With the panel using
   about 300 MiB, the agent fits next to it; do not offer this machine for
   automatic placement unless a server fits in what is left
   ([compute.md](compute.md#own-machines-for-automatic-placement)).
3. **Drive.** Storage → Connect Google Drive. 15 GB holds several small
   worlds with a few snapshots each.
4. **Cloud.** Clouds → Connect account, choose AWS, enter the credits and their expiry.
5. **Server.** Create a server with machine *Automatic* and the drive as its
   backup target. Its idle policy defaults to `release`. Under Bridge choose
   the VPS and a public port and save, then under Start in the cloud turn on **Create a
   machine when a player connects**. Press Start once: a VM is created, the server installs.
6. **Play.** Add plugins, invite friends to the bridge's address (or a domain
   pointing at it). The VM's own IP does not matter: players never see it.
7. **Everyone leaves.** After `idle_after` minutes the server stops, backs up
   to Google Drive, verifies, and the VM and its disk are deleted. The AWS
   bill stops.
8. **A friend connects.** The bridge answers "Starting: about 4 min left",
   creates a VM, restores the world from the drive and starts the
   server. The friend rejoins and plays on the restored world.

Not verified end to end against real AWS and Google Drive; the steps are
covered by unit tests with fakes (`lifecycle/application/ondemand/tests.rs`).
