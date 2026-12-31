---
art: home
order: 5
title: "Host a game server at home without port forwarding"
heading: "A game server at home without port forwarding"
description: "Your provider shares one address among many homes, or the router is not yours? How a small always-on machine gives a home game server a public address."
---
Port forwarding needs a public address and a router you control. Many providers now put several homes behind one address (CGNAT), and then no router setting helps. In a dorm or a rented flat the router may not be yours at all.

## The way around

The home machine does not wait for connections. It opens one itself, to a small machine with a public address, and keeps it. Players connect to the small machine, which passes their traffic through that connection. In Demand the small machine is called a **bridge**.

- Your home address stays private: players only ever see the bridge.
- Nothing is opened on the router.
- The game still sees the real address of each Minecraft player, if you turn on PROXY protocol.
- The bridge answers while the game sleeps, and [wakes it](/guides/minecraft-server-on-demand/).

## What the bridge has to be

Very little: it only passes packets. 1 GB of memory is enough, and one bridge serves all of your servers. [Oracle's free machines](/guides/free-game-server-oracle-cloud/) are a common choice, as is any cheap VPS.

Its place matters more than its size. Traffic goes from the player to the bridge and then to your home, so pick one close to you or between you and your friends.

## Setting it up

1. On the bridge machine run the command from **Machines → Add machine**. Do the same at home.
2. Open the game's port on the bridge, and TCP 8444 for the link between the two.
3. In the server's settings under **Address → Add a bridge**, choose the machine and the port.
4. Give your friends the bridge's address, or connect a Cloudflare domain and give the server a name.

## Friends in different countries

A server can have up to five bridges. That helps when a network in one country blocks the address of the first one. A single name can also lead each player to the bridge of their own country.

## Voice chat and maps

Mods such as Simple Voice Chat, Plasmo Voice or a web map need a port of their own. Open it under **Settings → Address**, and the bridges carry it too.
