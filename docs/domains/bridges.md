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
   the bridge port in its firewall, and for tunnels the tunnel port
   (`BRIDGE_TUNNEL_PORT`, default 8444). Oracle Cloud also needs an ingress
   rule in the VCN's security list.
2. In the server's settings, under Bridge, choose that machine, a public port,
   the protocol and the upstream, and save. The machine must be online.
3. Players connect to the address shown under the form. It is the bridge's
   address as the gateway sees it, or the public address typed in the form.

A bridge machine can serve several servers on different ports, and still run
servers of its own.

## Upstream modes

| Mode | Who dials | Use for | Protocols |
|---|---|---|---|
| Direct | the bridge dials the game machine at the address that machine connects to the gateway from, and the server's port | cloud VMs and VPSes with a public IP | TCP, UDP, both |
| Tunnel | the game machine's agent dials the bridge's tunnel port and keeps that connection open | home machines, NAS, anything behind NAT | TCP |

When the bridge and the game run on the same machine, a direct bridge dials
`127.0.0.1`. That gives a home server wake on connect without a second machine;
the bridge port must then differ from the server's port.

### Reverse tunnel

The game machine's agent opens one TLS connection per tunnelled server to
`<bridge address>:<tunnel port>` and sends the server id. The bridge accepts it
only if the client certificate's SHA-256 is that of the server's current
machine. Each player connection becomes a yamux stream (`tokio-yamux`) that the
game machine's agent connects to the game's local port. The agent keeps the
tunnel open while it runs and reconnects with backoff from 1 to 30 seconds.

UDP over a tunnel is planned: it needs datagram framing over the tunnel and a
session table on the game machine.

## Wake on connect

The bridge knows each server's state from control:

| Server | Bridge state | TCP connection | UDP packet |
|---|---|---|---|
| online | running | relayed | relayed |
| waking machine, installing, starting | starting | Minecraft: status and disconnect answered; others: held until running, up to 2 minutes | dropped |
| stopped, failed, machine offline | sleeping | Minecraft: status answered, a join starts the server; others: starts the server, then held as above | starts the server, dropped |

For Minecraft Java the bridge answers the Server List Ping itself with the MOTD
"Sleeping — join to start" (or "Starting — rejoin in about a minute") and the
server's real version and protocol, learned by pinging the server through the
bridge each time it comes online. Until it has seen the server once, it echoes
the client's protocol so the server does not show as incompatible. A login gets
the disconnect message "Starting, rejoin in ~1 min". A status ping never starts
the server: the multiplayer screen pings every saved server.

The packets (handshake, status request and response, ping and pong, login
disconnect) are implemented in `crates/agent/src/bridge/minecraft`, with a test
of the exact bytes; no crate covers the server side of these alone.

A knock sends `WakeRequest{server_id}`. Control starts the server only if the
requesting machine is that server's bridge, the server sleeps, no backup or
restore runs on it, and no bridge started it in the last minute. The start goes
through the same start command as the Start button and wakes a sleeping cloud
machine first; it never creates a machine for an automatic server that has none.
The console shows the start as made by "Bridge".

## Player counting

The idle check is unchanged: the game machine's agent pings the game on
`127.0.0.1:<server port>`, so every player counts whether they came through the
bridge or not. The bridge's own status answers happen only while the server
does not run, and its version ping is a status request, which the game does not
count as a player.

## Security

- **mTLS on the tunnel.** The bridge's tunnel certificate names
  `<machine id>.bridge.demand` and is signed by the gateway authority; control
  sends it, with its key, over the agent's mTLS session. Game machines trust
  only that authority and check the name. The bridge requires a client
  certificate from the same authority and checks its fingerprint against the
  server's current machine.
- **Ports.** A bridge opens exactly the configured public port of each bridged
  server, with the configured protocols, and the tunnel port only while one of
  its bridges uses a tunnel. Game machines open no ports for tunnels.
- **No open relay.** Every port relays to one upstream that control set: the
  server's machine and port. Nothing a player sends chooses the destination.
- **Wake requests** from any other machine are logged and dropped, and starts
  are limited to one a minute per server.
- **Addresses.** With a tunnel, players see only the bridge; the game machine's
  IP is not published.

## Protocol

Additions to `crates/protocol/proto/demand/agent/v1/`, with new field numbers
only:

| Message | Direction | Field |
|---|---|---|
| `BridgeSet` | control → bridge machine | `ControlMessage.bridge_set = 8` |
| `TunnelSet` | control → game machine | `ControlMessage.tunnel_set = 9` |
| `WakeRequest` | bridge machine → control | `AgentMessage.wake_request = 8` |

Both sets replace the previous one, so a lost update is fixed by the next.
Control sends them after Welcome and whenever a bridge's settings, a bridged
server's phase or machine, or a machine's session changes. Agents without
bridge support ignore them.

## Where the code is

| Part | Path |
|---|---|
| Settings, sets, wake, address | `crates/control/server/bridges/` |
| Public address of a server | `ServerService::public_address` in `crates/control/server/servers/application/address.rs` |
| Listeners, relay, Minecraft answers, tunnels | `crates/agent/src/bridge/` |
| Tests | `crates/agent/tests/bridge.rs`, `crates/agent/src/bridge/minecraft/mod.rs` |

## Limits

- The bridge's address comes from the gateway connection. If control and the
  bridge share a private network, that address is private: type the public
  address in the form.
- A direct bridge needs the game machine reachable from the bridge at the
  address it connects to the gateway from; otherwise use a tunnel.
- Listeners bind IPv4 (`0.0.0.0`).
- An agent run from `deploy/compose.yaml` (profile `agent`) publishes no
  bridge ports and reaches the game through the container's own loopback; run
  bridge and tunnel machines with the agent installed on the host, or give the
  container `network_mode: host`.
- Relayed connections reach the game from the bridge's address; PROXY protocol
  is not sent yet, so the game sees the bridge as every player's IP.
- The sleeping MOTD and messages are fixed English text.
- A port the bridge machine cannot bind (used by another program) is logged in
  the agent's log and not shown in the console yet.
