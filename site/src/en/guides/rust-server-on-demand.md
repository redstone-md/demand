---
art: desert
order: 3
title: "Rust server for friends that runs only while you play"
heading: "A Rust server that runs only while you play"
description: "Run a private Rust server that starts when one of your friends connects, sleeps when the last one leaves, and takes Oxide or Carbon plugins from uMod."
---
A Rust server wants 8 GB of memory or more even when nobody is on it. Renting such a machine all month for two evenings a week is what makes a private server feel expensive.

## Waking it by connecting

A friend connects to the usual address, `connect rust.example.com:28015`. The agent on that address accepts the connection, reads the player's SteamID and starts the server if the player is on your list. Their game shows a message with the time the start takes, and they connect again once it is up.

Use a list for Rust. The port is known, and without a list every scanner and server browser that sends a packet starts the server. Under **Settings → Players joining → My list** add the SteamID64 of each friend, up to 200.

The list saves machine hours. It is not a password: Rust itself still decides who may play.

## Ports

| Port | What for |
|---|---|
| 28015 UDP | the game |
| the query port, UDP | the server browser |
| 28082 TCP | Rust+, the phone app |

Demand gives a server its ports and opens the same ones on a [bridge](/guides/game-server-without-port-forwarding/), so a server at home needs no port forwarding.

## Plugins

Choose Oxide or Carbon in the server's game settings. The **Plugins** tab then searches uMod, installs a plugin with the ones it needs, checks the file against uMod's checksum, and lets you change its settings and permissions without opening a file. A plugin that failed to load is marked, with the reason from the console.

## At home or in the cloud

At home the server costs only power. If no machine of yours has 8 GB to spare, Demand can create one in your AWS or Google Cloud account when somebody connects, restore the last backup there, and delete it after the evening. The first start takes minutes, since the game has to be installed. Keeping the disk makes the next ones faster and costs a little storage.
