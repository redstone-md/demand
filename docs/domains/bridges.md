# Bridges

A bridge is an enrolled machine, the owner's or one lent by whoever sets it up, that listens on a public port
for one server running elsewhere. Players connect to the bridge; it relays them
to the game and starts the game when they knock while it sleeps. Bridges are
optional and off by default. They are the self-hosted form of the edge in
[networking.md](networking.md), built from machines the owner already has, such
as an Oracle Cloud Always Free VM with 1 GB of RAM.

What a bridge gives:

- a stable address while the game runs on cloud VMs whose IP changes at every
  start;
- a public address for a game on a home machine or behind NAT, without port
  forwarding and without showing that machine's IP;
- wake on connect: the server can sleep and still answer the multiplayer screen.

To give every server one lasting address without setting each up, use the
[entrance](moves.md#the-entrance), a bridge that Demand manages.

## Setting one up

1. Enrol the always-on machine like any other (Machines → Add machine). Open
   the bridge port in its firewall, and the link port (`BRIDGE_TUNNEL_PORT`,
   default 8444) when the game runs on another machine. Oracle Cloud also
   needs an ingress rule in the VCN's security list.
2. In the server's settings, under Address → Add a bridge (Set up by hand while an entrance
   is offered), choose that machine, a public port and
   the protocols, and save. The public address, the language, the number of links and
   PROXY protocol are under More settings. The
   machine must be online. The list has the machines of the server's owner and those
   you manage: an admin can put a member's server behind a machine of their own.
   The server's owner can then change that bridge or turn it off, not choose another
   machine of yours.
3. Players connect to the address in the list. It is the bridge's
   address as the gateway sees it, or the public address typed in the form.

### More than one bridge

Players in one country may not reach a bridge that everyone else can. A server
that has a bridge can get up to four more under Address → Add a bridge, each on
another machine, with its own port, links and public address.

- **One game, several ways in.** Every bridge relays the same game and wakes it.
  Transport, PROXY protocol, the wake list, the waiting room, the language and
  the cloud start are those of the first bridge. The game's further ports
  (query, Rust+) open on each bridge under their own numbers.
- **Names.** A [domain name](domains.md#several-names) of the server can lead to
  a chosen bridge, so `rust.example.com` and `rust-ru.example.com` enter through
  different machines.
- **Countries.** One name can also lead each player to the
  [bridge of their country](domains.md#by-the-players-country): list the
  countries of each further bridge, and everyone else gets the first.
- **Links.** The game's machine keeps links to every bridge. It leaves for
  Steam through the first one only, so the game is announced under one address;
  an agent older than 0.2.9 may pick any of them.
- **Limits.** A machine can be a bridge of one server once, and the game may move
  onto a bridge's machine and off again. The first bridge can be turned off only
  after the others are removed.

`server_bridges` holds the first bridge, `server_extra_bridges` the place of each
further one; `ExtraBridge::beside` makes it a full bridge out of both.

### Start when a player joins

A Minecraft Java server on one of the owner's own machines needs no second
machine to wake on join. The switch **Start when a player joins** (Settings →
Sleep, and a notice on the server's overview while it is off) sets up a bridge on the
server's own machine: the agent, which always runs there, answers players on a
public port and starts the game, which listens on another port.

- **Port.** The switch takes the first free port from 25565 up, skipping the
  ports of the machine's servers and bridges and the link port. Open it in the
  firewall and router. The game's own port never changes: if the game holds
  25565, players get 25566, unless the owner first saves another port for the
  game. The shown address and the DNS records follow the bridge.
- **New servers.** The box is ticked in the form for a new Minecraft Java
  server. If its machine is an own one that is online and it may sleep (an
  automatic server gets its first machine right away for this), the
  port in the form becomes the players' port and the game gets a free one from
  35565 up. API clients that leave out `wakeOnJoin` get no bridge.
- **Existing servers** stay as they are until the owner turns the switch on.
  The overview says so when a server goes to sleep and nothing can wake it.
- **Moving.** When the server moves to another own machine, by hand or by
  itself at a start, the bridge goes with it, on the same port if it is free
  there. Players need the new address unless the server has a domain, whose
  records follow. When it moves to a cloud, the bridge stays and relays.
- **Off** removes the bridge; players then use the game's own port again.
- Servers on cloud machines, and automatic ones before their first start, have
  no machine that stays on; for them the switch points to the Bridge form. A bridge set on another
  machine is never changed by the switch.

A bridge machine can serve several servers on different ports, and still run
servers of its own. The game machine opens no port: it always dials out to the
bridge, so it can sit behind NAT, at home or on a cloud VM whose address
changes.

## Architecture

```
player ──TCP/UDP──▶ bridge machine ══ N mTLS links (yamux) ══ game machine ──▶ game on 127.0.0.1
                    (public port)        dialled by the game machine
```

### Links

For each pair of bridge machine and game machine, the game machine's agent
keeps N links open to `<bridge address>:<link port>`. N is 2 by default and
1 to 4 per bridge; when servers of one pair ask for different numbers, the
largest wins. All servers of the pair share the links.

- A link is TCP, then TLS with client certificates: the game machine presents
  its machine certificate, the bridge a certificate for
  `<machine id>.bridge.demand`, both signed by the gateway authority. After
  TLS the game machine sends `DML1`; the bridge answers `1` or closes.
- The bridge accepts a link only from a machine whose certificate's SHA-256 is
  that of the current machine of at least one server bridged to it. When that
  changes, the machine's links are drained.
- yamux (`tokio-yamux`) runs on the link with a ping every 15 seconds; a link
  whose pings go unanswered for 30 seconds closes.
- A closed link is dialled again after 1, 2, 4 … 30 seconds, each a random
  point in the upper half of that step, so game machines do not reconnect in
  step after a bridge restart. A link that stayed up for 30 seconds resets
  the backoff.
- Draining: a link that is no longer wanted (its bridge left the set, or N
  went down) takes no new streams and closes once its streams end, at most 30
  seconds later. The bridge closes links of machines it no longer accepts the
  same way, and keeps at most 4 per machine, closing the oldest first.

### Streams

Every player TCP connection and every UDP flow is one yamux stream, opened by
the bridge on the machine's least-loaded link (fewest open streams). The
stream starts with a routing header:

| Bytes | Field |
|---|---|
| 1 | kind: 1 TCP, 2 UDP |
| 1 | length of the server id, 1 to 64 |
| n | server id |
| 16 + m | PROXY protocol v2 header |

The game machine looks the server id up in the servers it serves through this
bridge, connects to the game's port on `127.0.0.1` and answers `1`, or answers
`0` when the server is not one of them or the game does not listen. The bridge
tries the next link only when a link fails, not on a `0`.

UDP: the bridge keeps a flow per player address and port. Datagrams go over
the flow's stream with a two-byte length in front; the game machine sends them
from one local socket per flow, so replies come back on the same stream and
the bridge sends them to the player the flow belongs to. A flow silent both
ways for 60 seconds ends on both sides. At most 512 flows per port.

When the bridge and the game run on the same machine, there is no link and no
TLS: the bridge connects to `127.0.0.1:<server port>` itself. The bridge port
must then differ from the server's port.

### The way out to Steam

A Rust player's Steam ticket names the address they joined. Behind a bridge that is the bridge's address, but Steam
sees the server at the game machine's, so the server kicks everybody with "Steam Auth Error:
NetworkIdentityFailure". A Rust server whose bridge is on another machine therefore signs in to Steam from the
bridge:

- Control sets `ServerSpec.steam_through_bridge` when the bridge's agent has `FEATURE_STEAM_EXIT`. The agent then
  starts the container with `https_proxy=http://127.0.0.1:41808`, which Steam's library follows, and listens on that
  port inside the container's own network, so nothing else reaches it. A proxy the owner set stays instead.
- A connection to `*.steamserver.net`, where Steam's game servers sign in, becomes a stream that the game machine
  opens on a link: byte 3, the length and text of the server id, the length and text of the host, and two bytes of
  port. The bridge checks that the machine serves this server and that the host is Steam's, connects over IPv4 and
  answers `1`, or `0`. Every other connection, such as a plugin's or a download,
  leaves from the game machine, made inside the container's own network: the port opens nothing new to the server.
- While no link is up, the sign-in fails and Steam tries again. It leaves from the game machine only when the server
  has no bridge on another machine any more, since players then join it there.

Update the agents of both machines, then restart the server while the bridge is connected. An agent that runs in a container of its own cannot
open the port; players of such a server have to join the game machine's address.

### PROXY protocol v2

The bridge builds a PROXY protocol v2 header (`ppp` crate) for every stream:
the player's address as source, the bridge address the player reached as
destination, TCP or UDP, IPv4 or IPv6. What the game machine does with it
follows the server's PROXY protocol setting, off by default:

- **Off**: the header is dropped, and the game sees connections from
  `127.0.0.1`, as without a bridge.
- **On**: the header is written to the game before the player's bytes. For
  UDP it is put in front of every datagram.

Turn it on only for a game that reads the header, and turn it on in the game
at the same time; a game that does not expect it reads it as garbage:

| Game | Setting |
|---|---|
| Paper | `config/paper-global.yml`: `proxies.proxy-protocol: true` |
| Velocity | `velocity.toml`: `haproxy-protocol = true` |
| BungeeCord, Waterfall | `config.yml`, under the listener: `proxy_protocol: true` |
| Vanilla Minecraft | not supported: leave it off |

Paper and Velocity then require the header on every connection, including
the agent's own player count. So, for a server with PROXY protocol on, the
agent opens its status ping with a LOCAL header, which the game accepts and
which keeps the connection's own address. The bridge does the same for its
version ping.

## Wake on connect

The bridge knows each server's state from control:

| Server | Bridge state | TCP connection | UDP packet |
|---|---|---|---|
| online | running | relayed | relayed |
| creating or waking machine, restoring, installing, starting | starting | Minecraft: status answered, a join waits in the limbo; others: held until running, up to 2 minutes, or dropped while more than a minute is left | dropped |
| stopped, failed, machine offline | sleeping | Minecraft: status answered, a join starts the server and waits in the limbo; others: starts the server, then held as above | starts the server, dropped |

For Minecraft Java the bridge answers the Server List Ping itself. The entry
looks like the server: its icon, the first line of its MOTD, its player limit
and its version, as last learned by pinging it through the bridge after it came
online. The second line tells the state, and so does the message of a join that
cannot wait in the [limbo](#limbo):

| Server | Second line of the list | Join |
|---|---|---|
| sleeping | Sleeping — join to start (~90 s) | starts it; "Starting: about 90 s left. Join again in 2 minutes." |
| starting | Starting, a progress bar, "30 of ~90 s" | "Starting: about 60 s left. Join again in a minute." |
| starting, past the expected time | Starting, a full bar, "almost ready" | "Almost ready. Join again in a few seconds." |
| stopping, backing up, restoring | Saving the world — join, it starts after | "Saving the world. It will start right after." |

A status ping never starts the server: the multiplayer screen pings every saved
server.

- **Expected time.** Control measures every start from `Starting` to `Online`
  and keeps the last one per server (`server_bridges.start_seconds`). A start
  that failed, or whose beginning or end control did not see because the agent
  was reconnecting, is not counted. While a wake places a server and restores
  its backup, the time comes from the server's last wake instead (5 minutes
  before the first one). Before the first measured start only the elapsed time
  is shown.
- **Learned status.** The agent keeps what it learned in
  `<state-dir>/bridge-statuses.json`, so it survives a restart. The game's
  answer is untrusted: only the version, player limit, first MOTD line (text,
  colour and style, nothing clickable) and a PNG icon of up to 30 000
  characters are kept, from an answer of at most 256 KiB. A server the bridge
  has not seen yet shows its name in Demand and echoes the client's protocol,
  so it does not look incompatible.
- **Language.** English or Russian, set in the Bridge form (**Language for
  players**). The switch takes the language of the page it is turned on from;
  bridges made before this setting stay English.

### Who may wake it

By default every join starts the server, and for games other than Minecraft every
packet does, a scanner's or a server browser's included. **Settings →
Players joining** limits that:

| Choice | Who starts the server | Games |
|---|---|---|
| Anyone | every knock | all |
| Whitelist | players on `whitelist.json` and in `ops.json` | Minecraft Java |
| My list | the players the owner writes down, up to 200 | Minecraft Java by name, Rust and Valheim by SteamID64 |

The section is there once a join starts the server at all, and for the Steam games
if their bridge carries UDP. Anybody else leaves the server asleep; once it runs,
only the game decides who gets in.

- **Whitelist.** Control reads both files when the owner chooses this, whenever the
  server comes online or stops, and after a change on the Players page, and keeps the
  names: a sleeping server's files may be in a backup. Without a list read before,
  the server has to be started once.
- **Minecraft.** The bridge looks at the login's first packet, which has the name in
  every version, without taking it from the connection. Others see "Sleeping —
  starts for players on its list" and are told so when they join.
- **Rust** connects over RakNet. The bridge accepts the connection itself, asks who
  the player is as the server would, reads the SteamID from the answer and ends the
  connection with a message their game shows: how long the start takes, or that they are not on
  the list. With `-swnet` in the start line it connects through Steam's sockets instead.
- **Valheim**, and Rust with `-swnet`, use Steam's sockets (SteamNetworkingSockets
  over UDP). The bridge answers the client's challenge request; the reply carries the
  client's certificate with the SteamID. Players read nothing there: they time out and
  join again once the server runs. With crossplay on, Valheim connects through
  PlayFab, not through the port, and cannot be woken.
- **What it does not prove.** The bridge takes a name or a SteamID as it is told.
  Somebody who knows a listed one can wake the server with it, but not play: the game
  still checks its players. The list saves machine hours; it is not access control.
- The agent of the bridge's machine has to know lists (`FEATURE_WAKE_LIST`). An
  older one takes every knock, and the section says so.

The packets (handshake, status request and response, ping and pong, login
disconnect) are implemented in `crates/agent/src/bridge/minecraft`, with tests
of the exact bytes and JSON; no crate covers the server side of these alone.

### Limbo

A player who joins a Minecraft server that does not run yet waits at the bridge
and gets to the server without joining again. Control names the way in
`BridgeSpec.waiting`:

| Server | Client | Where the player waits | How they get to the server |
|---|---|---|---|
| vanilla, plugin servers, Fabric, Quilt | 1.20.5 and later, of the server's version | a small island, with the progress of the start as a boss bar | the client is told to connect again (the game's transfer packet) to the address it joined by |
| Forge, NeoForge, modpack eggs, unknown programs; or a client of another version | 1.21.6 and later | a window with the progress | as from the island |
| the same | 1.13 to 1.21.5 | the login screen | the bridge replays the login to the server on the same connection |
| any | older | turned away with the message above | joins again |

- **The island** is part of the agent; no other program runs for it. For each
  version `crates/agent/tools/record_limbo.py` builds it in Mojang's own server,
  joins, and keeps the packets that server sent (24 to 34 KB a version, in
  `limbo/rooms`). The agent sends them as they are and writes only the boss bar,
  title, keep-alive, transfer and disconnect itself. A new Minecraft version
  needs one run of the script and its protocol number in `rooms.rs`; until then
  its players wait on the login screen.
- **Which island** and the words on it are the owner's choice, under Settings →
  Waiting room: a cherry tree, a winter evening, the Nether or the End, a title
  and the line below it (`BridgeSpec.island`, `waiting_title`, `waiting_hint`).
  They are described in `crates/agent/tools/limbo_island.py`. Uploaded builds are
  not offered: every version numbers its blocks differently, so each build would
  have to be recorded again for each version.
- **The window** is a dialog of the game, shown to a client that is logged in and
  not configured yet. It needs no world, so mods have nothing to refuse. Older
  clients cannot show one. The island is not an option for them: a NeoForge
  client in a world whose server sent no mod settings fails in the first mod that
  reads its own.
- **The login screen** is kept by asking the client a login question it does not
  know every 10 seconds, which it answers with "unknown". The login has not
  begun, so mods, Mojang's check and the server's own rules work as always.
- **Transfers.** The game refuses a transferred player unless
  `accepts-transfers` is on. The bridge turns the transfer into a plain login,
  but only once for each player it sent on to that server in the last minute,
  told by their address. The setting need not be
  changed, and other transfers are refused as before.
- **Who waits is not checked:** the bridge has no Mojang session. The server
  checks the player when they reach it. A machine holds up to 200 waiting
  players, the next are turned away with the message.
- **The end of the wait.** A player leaves with "The server did not start" when
  the server still sleeps 45 seconds after the knock, does not take the
  connection within 5 seconds of being online, or after 30 minutes.

### Restarts, crashes and moves

Players of a Minecraft Java server behind a bridge are not thrown out when it goes
down for a moment. `BridgeSpec.keeps_players` tells the bridge that the server
comes back by itself: it takes players in without a knock, and lets them back in
once although the game refuses transfers.

| Why it goes down | Who is kept | How |
|---|---|---|
| Restart, a planned move | clients from 1.20.5, any login mode | control types the game's own `transfer <address> <port> @a` into the console, waits 1.5 seconds and stops the server |
| a crash, with "restart after a crash" on | clients from 1.20.5 of servers with `online-mode=false` | the bridge follows the packets to know when a player is in the world; when the connection breaks it waits up to 15 seconds for word that the server comes back, then sends the transfer packet itself |
| a crash with `online-mode=true` | nobody | the connection is encrypted between the client and the server, so the bridge cannot add a packet; the player joins again and waits as usual |

The server's console shows the command. A server older than 1.20.5 answers that it
does not know it, and its players are disconnected as before.

A knock sends `WakeRequest{server_id}`, at most once in 5 seconds. Control acts
only if the requesting machine is that server's bridge:

- **The server sleeps**: it starts through the same command as the Start button,
  which wakes a sleeping cloud machine first. Bridges start a server at most
  once a minute; a knock within that minute starts it when the minute is over.
- **It is stopping, or a backup, restore, release or change of its save works on
  its world**: the knock is remembered and the server starts when that ends. A server keeps one
  such knock for 15 minutes, also through a restart of the panel; it is dropped when the owner starts or
  stops the server by hand or removes the bridge.

The console shows "A player joined and started the server", and the overview's
facts say so while it runs. On a full machine it makes room first, as with the
Start button ([servers.md](servers.md#room)).

### Create a machine when a player connects

A knock starts an automatic server on the owner's own machines whenever one has
room ([lifecycle.md](lifecycle.md#where-a-server-starts)). When none has, the
server needs a new cloud machine, which costs money. The bridge creates one only
when **Create a machine when a player connects** is on in the
server's settings under **Start in the cloud**, for a bridge set up by hand and an
address at the entrance alike. It is off by default, and it is the single opt-in
that lets anyone who knows the address spend the owner's cloud credits.

With it on, a knock runs the same wake as the owner's Start button
([lifecycle.md](lifecycle.md#on-demand)): an own machine with room first, else
the cheapest cloud machine within budget, then restore and start, with actor
"Bridge". The same checks apply: the requesting machine must be the server's
bridge, and it starts at most once a minute. A second
knock while the wake runs creates nothing; one wake per server is in flight.

What caps the spending:

- clouds whose entered credits are used up or expired are skipped, and with
  none left the knock is refused;
- the machine created is the cheapest type that fits the server's memory;
- the server stops after `idle_after` minutes without players and, with
  `release`, its machine is deleted again;
- a knock creates nothing while a release runs; it is remembered and starts the
  server after it.

With the toggle off, a knock on a server without a machine is logged and
refused; the bridge keeps answering "sleeping".

## Player counting

The idle check is unchanged: the game machine's agent pings the game on
`127.0.0.1:<server port>`, so every player counts whether they came through the
bridge or not. With PROXY protocol on, the ping starts with a LOCAL header (see
above). The bridge's own status answers happen only while the server does not
run, and its version ping is a status request, which the game does not count as
a player.

## Link status

The bridge machine's heartbeat carries `BridgeTraffic`: links up, streams open,
and bytes sent to and received from game machines since its agent started. The
bridge badge on the machine card and page shows them in its tooltip.

## Security

- **mTLS on links.** The bridge's link certificate names
  `<machine id>.bridge.demand` and is signed by the gateway authority; control
  sends it, with its key, over the agent's mTLS session. Game machines trust
  only that authority and check the name. The bridge requires a client
  certificate from the same authority and accepts only machines that host a
  server bridged to it.
- **Ports.** A bridge opens exactly the configured public port of each bridged
  server, with the configured protocols, and the link port only while a server
  it bridges runs on another machine. Game machines open no ports.
- **No open relay.** Every port relays to one server that control set. A stream
  names a server id, and the game machine connects it only to the local port of
  a server it serves through that bridge. Nothing a player sends chooses the
  destination.
- **Wake requests** from any other machine are logged and dropped, and starts
  are limited to one a minute per server.
- **Addresses.** Players see only the bridge; the game machine's IP is not
  published.

## Protocol

Additions to `crates/protocol/proto/demand/agent/v1/`, with new field numbers
only:

| Message | Direction | Field |
|---|---|---|
| `BridgeSet` | control → bridge machine | `ControlMessage.bridge_set = 8` |
| `TunnelSet` | control → game machine | `ControlMessage.tunnel_set = 9` |
| `WakeRequest` | bridge machine → control | `AgentMessage.wake_request = 8` |
| `BridgeTraffic` | bridge machine → control | `Heartbeat.bridge_traffic = 6` |
| minutes until a start ends, for agents that know no seconds | control → bridge machine | `BridgeSpec.starting_minutes = 9` |
| seconds since the start began, and seconds it is expected to take | control → bridge machine | `BridgeSpec.start_elapsed_seconds = 10`, `start_seconds = 11` |
| server name and language of the texts | control → bridge machine | `BridgeSpec.name = 12`, `language = 13` |
| whose knocks count; absent for everybody's | control → bridge machine | `BridgeSpec.wake_list = 47` |
| the world is being saved, and a start waits for that | control → bridge machine | `BridgeSpec.saving = 14`, `start_queued = 15` |

`BridgeSpec.upstream` is `tunnel = 5` (over links) or `loopback = 8` (same
machine, with its `proxy_protocol`). `direct = 4` is deprecated: agents treat
it as no upstream. `TunnelSpec` carries `links = 5` and `proxy_protocol = 6`.

Both sets replace the previous one, so a lost update is fixed by the next.
Control sends them after Welcome and whenever a bridge's settings, a bridged
server's phase or machine, or a machine's session changes. Agents without
bridge support ignore them.

In the database, `server_bridges` gains `links` (default 2) and
`proxy_protocol` (default false). The `mode` column stays and always holds
`tunnel`; rows saved as `direct` are rewritten to `tunnel` by the migration.
`create_machine` (default false) holds the toggle above. `language` (default
`en`) and `start_seconds` (default 0) hold the texts' language and the length of
the last start. `wakers` (default `anyone`), `wake_listed` and `wake_whitelist` hold
who may wake the server.

An older agent ignores the new fields: it shows its fixed English texts with
minutes, and "Sleeping" while the world is saved, but its knocks are remembered
all the same, one in 30 seconds. A newer agent with an older control shows English texts without
times.

## Where the code is

| Part | Path |
|---|---|
| Settings, sets, wake, address | `crates/control/server/bridges/` |
| Public address of a server | `ServerService::public_address` in `crates/control/server/servers/application/address.rs` |
| Listeners, UDP flows, Minecraft answers | `crates/agent/src/bridge/` |
| Who knocks over UDP: RakNet, Steam's sockets | `crates/agent/src/bridge/doorman.rs`, `raknet.rs`, `steam.rs` |
| Limbo | `crates/agent/src/bridge/minecraft/limbo/`, `crates/agent/tools/` |
| Links: hub, game machine side, wire format | `crates/agent/src/bridge/link/` |
| PROXY protocol v2 | `crates/agent/src/bridge/proxy/` |
| Tests | `crates/agent/tests/bridge/`, `crates/agent/tests/limbo.rs`, `crates/agent/src/bridge/minecraft/mod.rs` |

## Limits

- A bridge set up by hand relays only the server's own port. The entrance relays
  a game's [extra ports](servers.md#ports) too.
- The bridge's address comes from the gateway connection. If control and the
  bridge share a private network, that address is private: type the public
  address in the form.
- Listeners bind IPv4 (`0.0.0.0`). For UDP the PROXY header's destination is
  `0.0.0.0:<port>`, since the socket is not bound to one address.
- An agent run from `deploy/compose.yaml` (profile `agent`) publishes no
  bridge ports and reaches the game through the container's own loopback; run
  bridge and game machines with the agent installed on the host, or give the
  container `network_mode: host`. On a small VPS that runs the panel, install
  the agent on the host next to the Compose stack and use it as the bridge
  ([deployment.md](../deployment.md#games-on-the-panels-machine)); not
  verified end to end.
- Expected times are the last ones seen. A wake's length is kept in memory, so
  after a restart of the control plane the first wake uses 5 minutes.
- With PROXY protocol off, the game sees every player at a local address. Bans
  by IP then hit everyone, and Bukkit-based servers may refuse quick joins
  (`connection-throttle` in `bukkit.yml`; `-1` turns it off).
- "Saving the world" is also shown while the owner restores a backup.
- Link status counts bytes since the agent started; it resets when the agent
  restarts.
- A port the bridge machine cannot bind (used by another program) is logged in
  the agent's log and not shown in the console yet.
