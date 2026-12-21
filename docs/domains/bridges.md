# Bridges

A bridge is one of the owner's enrolled machines that listens on a public port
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

## Setting one up

1. Enrol the always-on machine like any other (Machines → Add machine). Open
   the bridge port in its firewall, and the link port (`BRIDGE_TUNNEL_PORT`,
   default 8444) when the game runs on another machine. Oracle Cloud also
   needs an ingress rule in the VCN's security list.
2. In the server's settings, under Bridge, choose that machine, a public port,
   the protocols, the number of links and PROXY protocol, and save. The
   machine must be online.
3. Players connect to the address shown under the form. It is the bridge's
   address as the gateway sees it, or the public address typed in the form.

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
| creating or waking machine, restoring, installing, starting | starting | Minecraft: status and disconnect answered; others: held until running, up to 2 minutes, or dropped while more than a minute is left | dropped |
| stopped, failed, machine offline | sleeping | Minecraft: status answered, a join starts the server; others: starts the server, then held as above | starts the server, dropped |

For Minecraft Java the bridge answers the Server List Ping itself with the MOTD
"Sleeping — join to start" (or "Starting — rejoin in about N min") and the
server's real version and protocol, learned by pinging the server through the
bridge each time it comes online. Until it has seen the server once, it echoes
the client's protocol so the server does not show as incompatible. A login gets
the disconnect message "Starting, rejoin in ~N min". N comes from control in
`BridgeSpec.starting_minutes`: the time left of a wake in flight, measured
against the server's last wake (5 minutes before the first one), and refreshed
whenever control sends the bridge set. A status ping never starts
the server: the multiplayer screen pings every saved server.

The packets (handshake, status request and response, ping and pong, login
disconnect) are implemented in `crates/agent/src/bridge/minecraft`, with a test
of the exact bytes; no crate covers the server side of these alone.

A knock sends `WakeRequest{server_id}`. Control starts the server only if the
requesting machine is that server's bridge, the server sleeps, no backup or
restore runs on it, and no bridge started it in the last minute. The start goes
through the same start command as the Start button and wakes a sleeping cloud
machine first. The console shows the start as made by "Bridge".

### Create a machine when a player connects

A knock starts an automatic server on the owner's own machines whenever one has
room ([lifecycle.md](lifecycle.md#where-a-server-starts)). When none has, the
server needs a new cloud machine, which costs money. The bridge creates one only
when **Create a machine when a player connects** is on in the
server's Bridge settings. It is off by default, and it is the single opt-in
that lets anyone who knows the address spend the owner's cloud credits.

With it on, a knock runs the same wake as the owner's Start button
([lifecycle.md](lifecycle.md#on-demand)): an own machine with room first, else
the cheapest cloud machine within budget, then restore and start, with actor
"Bridge". The same checks apply: the requesting machine must be the server's
bridge, no backup or restore may run, and one knock a minute at most. A second
knock while the wake runs creates nothing; one wake per server is in flight.

What caps the spending:

- clouds whose entered credits are used up or expired are skipped, and with
  none left the knock is refused;
- the machine created is the cheapest type that fits the server's memory;
- the server stops after `idle_after` minutes without players and, with
  `release`, its machine is deleted again;
- a knock creates nothing while a release runs.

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
| minutes until a wake ends | control → bridge machine | `BridgeSpec.starting_minutes = 9` |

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
`create_machine` (default false) holds the toggle above.

## Where the code is

| Part | Path |
|---|---|
| Settings, sets, wake, address | `crates/control/server/bridges/` |
| Public address of a server | `ServerService::public_address` in `crates/control/server/servers/application/address.rs` |
| Listeners, UDP flows, Minecraft answers | `crates/agent/src/bridge/` |
| Links: hub, game machine side, wire format | `crates/agent/src/bridge/link/` |
| PROXY protocol v2 | `crates/agent/src/bridge/proxy/` |
| Tests | `crates/agent/tests/bridge/`, `crates/agent/src/bridge/minecraft/mod.rs` |

## Limits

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
  ([deployment.md](../deployment.md#panel-and-bridge-on-one-host)); not
  verified end to end.
- The "starting" minutes are an estimate from the last wake, kept in memory;
  after a restart of the control plane the first wake uses 5 minutes.
- Link status counts bytes since the agent started; it resets when the agent
  restarts.
- The sleeping MOTD and messages are fixed English text.
- A port the bridge machine cannot bind (used by another program) is logged in
  the agent's log and not shown in the console yet.
