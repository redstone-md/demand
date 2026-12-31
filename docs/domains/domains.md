# Domains

Optional and off until an owner connects a zone. Demand then keeps DNS
records for servers named in that zone, so players type `smp.example.com`
instead of an IP and a port, and the name keeps working when a cloud machine
comes back with a new IP.

Code: `crates/control/server/domains/`.

## Flow

1. **Connect a zone.** On the Domains page the owner picks a provider, pastes
   an API token and clicks *Show zones*. Demand lists the zones the token can
   see; nothing is stored yet. A token can see a zone it cannot edit, so the
   owner makes sure it has DNS edit permission for the zone they pick; a
   missing permission shows up as an error on the first record. The token
   is sealed with the master key (AES-256-GCM, like cloud keys) and never sent
   back to the browser. *Replace token* on a zone's card swaps in a new token,
   such as after the old one was rolled; it is kept only if it sees the same
   zone at the provider. A member with `domains.manage` from the owner sees
   the owner's zones and can connect one to the owner's account; the server's
   Domain field needs `server.settings` (see [identity](identity.md)).
2. **Name a server.** In a server's settings, *Address → Domains* takes a zone
   and a name such as `smp` or `play.eu`. The field previews the records and
   shows their status: applied, pending (the machine is offline, so its address
   is unknown) or error, with the provider's message. When the address is
   known but cannot get records, such as a private IP, the field says so
   instead of previewing them; the server decides this, not the browser.
3. **Records follow the server.** The reconciler points the records at the
   server's public address and keeps them there.
4. **Connect address.** The server's page shows the name as its address once
   the records point at the server's current public address: the name alone
   when the game uses SRV, else `name:port`. Until then, and without a domain,
   it shows the public `ip:port`.

### Several names

A server has up to ten names, in one zone or several. Each leads to the server's
own address, that of its first bridge or machine, or to one of its
[further bridges](bridges.md#more-than-one-bridge). When that bridge is removed,
the name goes back to the server's own address. The server's page shows the
first name; the others are in its settings, each with its status. A name's
records are kept, refreshed and removed on their own. A change of any of them
takes the server's lock.

### By the player's country

A name can also lead to *the bridge of the player's country*: one address for
everyone, and nobody has to know which bridge works for them. Each further
bridge has a list of countries (in the bridge's own settings under Address); everyone else gets the
first bridge. A country belongs to one bridge of a server.

Cloudflare's free DNS answers everyone alike, so Demand hands such a name over
to the bridges, which answer DNS for it themselves:

| Record | Name | Value |
|---|---|---|
| `A` or `AAAA` | `ns<i>-<name>.<zone>` | the public IP of bridge `i`, the first being 1 |
| `NS` | `<name>.<zone>` | `ns<i>-<name>.<zone>`, once per bridge |

- **Open port 53**, UDP and TCP, on every bridge. The agent listens there only
  while it has such a name, on the machine's public address, so a local
  resolver such as systemd-resolved stays as it is.
- Demand asks each bridge like a resolver would before it hands the name over.
  Bridges that do not answer are left out and named in the name's status; while
  none answers, the records stay as they were. It asks again with every refresh.
- The country is that of the network the resolver names with the question
  (EDNS client subnet), else of the resolver itself. Players whose resolver is
  in another country and does not send it get the bridge of that country.
- An offline bridge is left out of the answers. Resolvers keep an answer for 60
  seconds, and ask another bridge when one is silent.
- Games without SRV cannot tell players the port: give all bridges the same one.
- A label has at most 59 characters, to leave room for `ns1-`.

The countries are [IP Geolocation by DB-IP](https://db-ip.com) (CC BY 4.0). The
panel downloads the month's file from `download.db-ip.com` once a server has
such a name, keeps it in memory and sends each bridge the ranges of the
countries it needs. Without it everyone gets the first bridge.

Code: `application/by_country.rs`, `infrastructure/{countries,name_servers}.rs`,
and `crates/agent/src/names/`.

## Records

| Record | Name | Value |
|---|---|---|
| `A` or `AAAA` | `<name>.<zone>` | the server's public IP |
| `SRV` | `<service>.<name>.<zone>` | `0 5 <port> <name>.<zone>` |

SRV services come from the egg:

- tags `srv:_<service>._tcp` or `srv:_<service>._udp` on the egg name them;
- without such tags, Minecraft Java servers and Java proxies (Velocity,
  BungeeCord) get `_minecraft._tcp`, and TeamSpeak 3 and 6 get `_ts3._udp`;
- other games, Bedrock included, get the address record only, and players add
  the port.

Every record has a TTL of 60 seconds and proxying off: game traffic is not
HTTP and cannot pass Cloudflare's proxy.

## Public address

`ServerService::public_address` in the servers domain is the one place that
says where players reach a server. Today it is the address the machine's agent
connects to the gateway from (`LiveStatus.address`), with the server's port;
its host is `None` while the machine is offline. For a server behind a
[bridge](bridges.md) it is the bridge's port and the bridge's public host, or
else the IP its machine connects from, so the records point at the bridge. A host name, such as that of an entrance
beside the panel, is looked up in DNS, and the records follow its IP. While no
IP is found, applied records stay and a new name waits.

Only global unicast addresses are published. Private, loopback, link-local,
carrier-grade NAT, documentation, multicast and reserved ranges set the domain
to error. An IPv4 address mapped
into IPv6 is judged as IPv4. A machine on the same LAN as the panel therefore
cannot get a record.

## Reconciler

The reconciler computes the desired records, reads the records at the
server's names and those it created, and applies only the difference: create,
update, delete. It is idempotent; a pass with nothing to change calls no write
endpoint.

| Trigger | What runs |
|---|---|
| Saving the Domain field | that server, at once |
| Saving the server's settings (machine, port) | that server, after the response |
| Saving or turning off the server's bridge | that server, after the response |
| Deleting the server | its records are deleted after the response |
| Every 15 s | servers whose public address differs from the one last applied: an automatic machine created at the first start, a woken cloud machine with a new IP, an entrance whose name points elsewhere now |
| Every 15 s | servers whose change is not done: a new name waiting for the machine, a name given up whose records are still to be deleted, and, at most once a minute, a server whose last change failed |
| At start and every 5 min | every server, compared with the provider, which puts back records edited by hand and retries errors |
| Removing the domain | its records are deleted at once |

Other modules trigger a server's pass with
`domains::presentation::refresh_later(&ctx, &server_id)`, or
`DomainService::refresh` outside a request.

While a machine is offline the records stay as they are: they point where
the server last ran.

Changes to one server's records run one at a time, under a lock per server:
a save, a refresh and a reconciler pass never write the same records at once,
and a pass over many servers holds each lock only while it changes that
server. Removing a zone waits for every running change and holds new ones
back, and a save reads its zone under the server's lock, so no record is
written into a zone that is being removed.

Before its first record is written, a new name is stored only as records to
delete, next to the previous name; it becomes the server's name once the
change succeeds and that save is accepted. Each record id is stored as soon
as the provider returns it; when an id cannot be stored, the change stops
there and reports an error. A failure halfway through therefore leaves the
previous name in place and the new name's records queued for deletion. A
crash in the moment between a create and the save of its id loses that id:
the address record is still found by its name. SRV records are looked up by
name only for a server that still exists, whose game's services are known.
Cleanup rows (of a deleted server, or of a name another server took) keep only
the stored record ids, so an SRV record lost that way is left behind and must
be removed by hand; it carries the marker.

## Safety

- Demand only changes records whose comment is `managed by Demand <name id>`;
  a server's first name has the server's id. It sets that comment on each
  record it creates.
- A name already held by a record Demand did not create (an `A`, `AAAA` or
  `CNAME` at the host, or an `SRV` or `CNAME` at an SRV name) is refused with
  an error that names it. Other records at the name, such as `TXT`, are left
  alone. Records of another server are treated the same way.
- Two servers cannot take the same name in a zone; a unique index on zone and
  name enforces it, also for two servers saved at the same moment.
- A new name is applied before the old one's records are deleted. The old
  name is kept on the row as given up until the new one is applied, which may
  wait for the machine to connect; then its records are deleted, and a delete
  that fails is retried by the next pass. If the new name is refused, the old
  one stays the server's name with its records, and the records this attempt
  created for the refused name are deleted; records a name had before, such
  as a name the server is taking back, are left alone. When that delete
  fails, the records stay queued on the row for the next pass; a server that
  had no name before gets a row with no current name, which only waits for
  that delete and is never applied.
- Removing a zone deletes only that zone's records. A server moving to a name
  in the removed zone gets its previous name, in another zone, back, with the
  records it still has there.
- Right before Demand updates or deletes a record it reads it again and skips
  it when it is gone or the marker is gone; a failed read stops the change.
- A server that fails in a reconciler pass is logged and the pass goes on.
- The zone apex and wildcards cannot be taken.
- Removing a zone that servers use is refused, unless the owner confirms
  deleting their records with it.

## Providers

| Provider | Status |
|---|---|
| Cloudflare | supported |
| Hetzner DNS | planned |
| deSEC | planned |
| Route 53 | planned |

A provider is a `DnsProvider` (list zones, list records at a name, read one
record, create, update, delete) and a `DnsProviderKind` value. The Cloudflare
client uses `reqwest` with typed serde structs against API v4; the
`cloudflare` crate was last released in March 2025 and is not used.

### Cloudflare token

Create the token under *My Profile → API Tokens → Create Token* with:

| Permission | Why |
|---|---|
| Zone · DNS · Edit | create, update and delete the server's records |
| Zone · Zone · Read | list the zones for the picker |

Scope it to the zones Demand may use.

## Limits

- One name per server, one zone per name.
- A server behind NAT gets the router's public address; the port must be
  forwarded there.
- The public address comes from the agent's connection, so a gateway behind a
  TCP proxy that hides the client address gives the proxy's address.
- A machine with IPv4 and IPv6 gets one record, for the family its agent
  connects with.
- A change of the egg's SRV services is picked up by the 5 minute pass.
- Cloudflare's free plan limits record comments to 100 characters; the marker
  takes 54.
- Demand reads a record again right before it changes it, but providers offer
  no conditional write: an edit made by hand in the moment between that read
  and the write can still be overwritten. The marker on the record shows it is
  Demand's.
- Every record name, including the SRV names, must fit in 253 characters.
