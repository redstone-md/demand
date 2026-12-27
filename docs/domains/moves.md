# Moves

Any machine with the agent can run any server, and a server may run on three of
them in one day. The `moves` domain (`crates/control/server/moves`, in the agent
`crates/agent/src/transfer`) knows where a server's data is, brings it to the
machine that runs it next, and keeps a spare copy for the day that machine is
off. Nothing has to be set up; backups ([storage.md](storage.md)) are not needed
for it. The address players use is the [entrance](#the-entrance).

## Moving

A start that goes to another machine ([lifecycle.md](lifecycle.md#where-a-server-starts))
copies the data straight from the old one first. The overview shows "Moving the
world to VPS: 40%", and so does Minecraft's multiplayer list.

1. The server is stopped on the old machine and kept from starting there.
2. The old machine's agent lists its files; the new one answers with those it
   lacks, and only they are sent, over the gateway (`Gateway.Transfer`, mTLS).
   Control passes chunks of 256 KiB on and stores nothing, so machines need no
   way to reach each other, and a slow side slows the other down.
3. The new machine checks every file's SHA-256 and moves the finished copy into
   place at once. Only then does the server's home change.
4. The server starts. The old machine keeps its files as a spare, so moving back
   sends only what changed since.

Until step 3 ends the old machine has everything and can start the server again.
A dropped connection goes on where it was; Demand waits 5 minutes for a machine
to come back. File changes and other starts are refused while the data moves.

- The egg's exclude list applies as it does to backups. Saves (`.demand/saves`)
  and the note of an installed modpack travel along.
- Modes, owners and links are kept; links are never followed, and special files
  and setuid bits are left out. All paths stay in the server's folder (`cap-std`).
- The new machine needs room for what it lacks plus 512 MiB. The most is one
  million files.
- An agent without `FEATURE_COPIES` cannot take part: a move then needs a backup,
  as before, or the refusal names the machine whose agent to update.

One 1 GB world of 20 files took 20 to 46 seconds in debug builds with all three
machines on one host, and a second going back unchanged. Between real machines
the slower upload decides: about 90 seconds a GB at 100 Mbit/s.

## Spare copies

A server that ran is copied to another of the owner's own machines after each
stop, and while people play every 15 minutes (Settings → Spare copy: off, 5, 15, 30 or
60). Changed files only are sent. The machine that already has a copy is taken first,
then the one with most free disk; at most two copies stay beside the live data.

- Minecraft Java pauses saving meanwhile (`save-off`, `save-all flush`,
  `save-on`). Other games' files are read as they are, and one that keeps changing
  may be caught half-written.
- After a stop no copy is made when a backup after each stop holds the same.
- With one machine only there is nowhere to copy to: a backup target is the way
  to survive its loss.

## When the machine is gone

A machine counts as gone after 60 seconds offline.

| The newest copy or backup | What happens |
|---|---|
| holds everything: made after the last stop | the server starts from it elsewhere, without a question |
| is older | the overview asks: "PC is off. Start on VPS from the copy made 8 minutes ago?" |

A player's join never goes back in time by itself, unless the owner allowed it
for that server (Settings → Spare copy → When its machine is off); the
multiplayer list says "Offline" until then. A server kept on one machine is
moved only by the button, never by a join.

When the old machine returns, a game still running there is stopped, and its data
is set aside. The overview tells the owner, who either goes on with those files
(what the server has now is set aside instead) or deletes them. Data that is no
newer than the copy goes without a question.

### Never two at once

Every change of a server's home raises its epoch. Agents keep the last one they
saw on disk and refuse a start with an older one; at each connection control
tells the machine which servers live there and which have left. While a machine
is cut off, its game may run on for the people connected to it directly; when
it is back, that game stops and its files are set aside.

## The entrance

The entrance is one machine that is always on and gives servers their address.
It relays players to wherever each server runs and wakes it, so the address stays
the same after every move. It is a [bridge](bridges.md) that needs no form.

- If the panel has a public address and an agent runs beside it, that machine is
  the entrance by itself. Otherwise the owner turns on **Entrance** on the page of
  a machine with a public address. Cloud machines cannot be one: they sleep.
- New servers get an address there. Existing ones keep theirs, and Settings →
  Address offers the new one.
- The game's own port and its [extra ports](servers.md#ports) are relayed, TCP
  and UDP, under the same numbers. Open them in the entrance's firewall, and the
  link port (8444) for the other machines.
- A server that runs on the entrance itself listens on the loopback address
  behind it, so its port does not change either.
- While the entrance is off, its addresses do not work. It carries all the
  traffic, so choose one with a good connection.
- With a [domain](domains.md) the records point at the entrance. Pointing them
  directly at the machine that runs the game, to save the detour, is not built:
  players would wait for DNS after every move.

## Limits

- Tested with three agents and Docker daemons on one host and a stand-in for the
  Minecraft server; not on machines far apart nor with a real modded world.
- Copies are kept as plain files under `<data-dir>/copies` and are not encrypted.
  They go only to the owner's own machines.
- A machine with an ARM processor gets Java games and those whose egg brings a
  [box64 image](games.md#arm-machines): other eggs download x86 programs.
