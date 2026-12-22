# Networking

The edge gives every server a stable address, wakes sleeping servers when a
player connects, and relays traffic to wherever the server runs now. Cloud VMs
get a new IP on each start; the address players use never changes.

Bridges ([bridges.md](bridges.md)) are what ships today: the edge role on a
machine the owner enrolled, set per server, or for all of them as the
[entrance](moves.md#the-entrance).

## Where the edge runs

| Edition | Edge |
|---|---|
| Self-hosted | built into the main binary, on by default; `demand edge` runs it on another machine |
| SaaS | Demand's edge nodes behind TurtleGuard TCP/UDP DDoS protection |

Without an edge, the control plane can keep DNS records pointed at each
server with a short TTL; see [domains](domains.md). Players then connect to the
VM directly and wake-on-connect is not available.

## Addressing

Each server gets an allocation on the edge: a port, and for Minecraft Java a
hostname, since the handshake carries it. Several Minecraft servers can share
port 25565 and be told apart by hostname. Other games get their own port from
the edge's port range.

## Wake handlers

| Handler | Sleeping server | Player joins |
|---|---|---|
| `minecraft` | answers Server List Ping itself: MOTD "Sleeping — join to start", or "Busy: DST is running, 3 players" when its machine is full | starts the server and keeps the player in the [limbo](bridges.md#limbo) until it runs |
| `bedrock` | answers the RakNet ping with the same MOTD | starts the server |
| `first-contact` (TeamSpeak, Mumble) | no answer | the first UDP packet or TCP connection on the allocation starts the server; the client's next attempt connects |
| none (other UDP games) | no answer | start from the UI, the bot or a share link |

Once the server is online, the edge relays the connection.

## Reaching the game

| Game machine | Path from the edge |
|---|---|
| Public address (cloud VM, VPS) | the edge connects to the VM directly |
| Behind NAT (home PC, NAS) | the agent opens a QUIC connection to the edge; TCP connections ride QUIC streams and UDP packets ride QUIC datagrams (RFC 9221) |
| Same network as the edge | the edge connects over the LAN |

The agent opens the tunnel only while a server on its machine runs, so an
idle machine keeps just the gateway connection. The tunnel is separate from the
gRPC control stream, so console traffic never queues behind game packets.

## Relay

- TCP: `splice(2)` between sockets, so payload stays in the kernel.
- UDP: one upstream socket per client address, dropped after 2 minutes of
  silence.
- PROXY protocol v2 is sent only when the overlay sets `proxy_protocol: true`
  and names the config change that turns it on, which the agent applies
  before start (for Paper: `proxies.proxy-protocol: true` in
  `config/paper-global.yml`). The game then sees real player IPs.
- Route updates come from the control plane; the edge keeps no database.

The edge runs on a single-threaded tokio runtime and must stay within the
resource budget in [architecture.md](../architecture.md#resource-budget).
