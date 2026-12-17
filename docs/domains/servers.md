# Servers and libraries

## Entities

| Entity | What it is |
|---|---|
| `Server` | one game world: an egg, variables, chosen image, data, snapshots, schedule |
| `Library` | a group of servers that share capacity, with a limit on how many run at once |
| `Allocation` | a public port on the edge that a server answers on |
| `Snapshot` | a point-in-time copy of a server's data in storage |

Every server belongs to exactly one library. A server created on its own gets
a library of one.

## Library

A library holds the data of all its servers and runs at most
`max_running` of them at a time.

```yaml
library: friends
max_running: 1
servers: [minecraft-paper, dont-starve-together, valheim]
capacity:
  kind: machine        # machine | cloud
  machine: home-nas    # a registered node, for kind: machine
```

### Sizing

The capacity a library needs is the heaviest set of servers that may run at
the same time:

- RAM and CPU: the sum of the `max_running` largest requirements;
- disk: the sum over all servers whose data stays on the machine.

Example with `max_running: 1`: Minecraft needs 4 GB, DST 2 GB, Valheim 3 GB →
the library needs a 4 GB machine, not 9 GB.

For `kind: cloud` there is no fixed machine. Each start creates a VM sized for
that one server, so DST starts on a smaller and cheaper VM than Minecraft.

### Admission on start

When a start would exceed `max_running` or the machine's capacity, the
scheduler looks at the running servers of the library:

1. It picks idle servers (no players), smallest first, until stopping them
   frees enough slots, memory and CPU for the requested server. Those servers
   save, stop and snapshot, then the requested server starts. This is a swap.
2. If stopping every idle server still does not free enough, the start is
   refused and nothing is stopped. The owner sees
   which server holds the machine and how many players are on it, and may
   stop it by hand.

Owners, admins and operators can stop a server that has players. A member with
start permission can trigger a swap only from an idle server.

### Data placement

| Capacity | Where data lives between sessions | Switch time |
|---|---|---|
| Fixed machine (VPS, home PC, NAS) | on the machine's disk, plus snapshots in storage | seconds |
| Fixed machine, disk full | least recently played servers are evicted to storage only | restore time |
| Cloud, cold | storage only | VM creation + restore |
| Cloud, warm | the stopped VM's disk | VM start |

Eviction never removes the last snapshot. A server is evicted only after its
latest snapshot is verified.

## Server settings

| Setting | Default | Meaning |
|---|---|---|
| `idle_after` | from the overlay, else 10 min | no players for this long → sleep |
| `max_session` | none | hard stop after this long, for budgets |
| `schedule` | none | cron windows when the server may run or must stop |
| `sleep_mode` | `cold` on cloud, `resident` on fixed machines | see [lifecycle.md](lifecycle.md) |
| `snapshot_every` | none | snapshots while online, off by default |
| `keep_snapshots` | 7 daily, 4 weekly | retention passed to rustic `forget` |
