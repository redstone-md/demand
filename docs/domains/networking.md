# Networking

The edge gives every server a stable address, wakes sleeping servers when a
player connects, and relays traffic to wherever the server runs now. Cloud VMs
get a new IP on each start; the address players use never changes.

## Where the edge runs

| Edition | Edge |
|---|---|
| Self-hosted | built into the main binary, on by default; `demand edge` runs it on another machine |
| SaaS | Demand's edge nodes behind TurtleGuard TCP/UDP DDoS protection |

Without an edge, the control plane can update a DNS record (Cloudflare API)
with a short TTL on each start. Players then connect to the VM directly and
wake-on-connect is not available.

## Addressing

Each server gets an allocation on the edge: a port, and for Minecraft Java a
hostname, since the handshake carries it. Several Minecraft servers can share
port 25565 and be told apart by hostname. Other games get their own port from
the edge's port range.

## Wake handlers

| Handler | Sleeping server | Player joins |
|---|---|---|
| `minecraft` | answers Server List Ping itself: MOTD "Sleeping — join to start", or "Busy: DST is running, 3 players" when the library is full | starts the server, disconnects the player with "Starting, rejoin in about N s" |
| `bedrock` | answers the RakNet ping with the same MOTD | starts the server |
| `udp-any` (TeamSpeak, Mumble) | no answer | the first packet starts the server; the client's next attempt connects |
| none (other UDP games) | no answer | start from the UI, the bot or a share link |

Once the server is online, the edge relays the connection.

## Relay

- TCP: `splice(2)` between sockets, so payload stays in the kernel.
- UDP: one upstream socket per client address, dropped after 2 minutes of
  silence.
- PROXY protocol v2 is sent to games that support it (Paper, Velocity), so the
  game sees real player IPs.
- Route updates come from the control plane; the edge keeps no database.

The edge runs on a single-threaded tokio runtime and must stay within the
resource budget in [architecture.md](../architecture.md#resource-budget).
