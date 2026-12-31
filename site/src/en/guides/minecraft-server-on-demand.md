---
art: snow
order: 1
title: "Minecraft server that starts when a player joins"
heading: "A Minecraft server that starts when you join"
description: "How to run a Minecraft server that sleeps while empty, starts by itself when somebody joins, and lets them wait on a small island instead of an error."
---
A server for a few friends is empty most of the week, yet it holds its memory all the time. The usual answers are to leave it on, or to ask whoever owns the machine to start it. A third way is to let the join itself start it.

## What the player sees

1. In the server list the sleeping server still answers. Its message says that it is asleep and starts on a join.
2. The player joins as always. With Minecraft 1.20.5 or later, on vanilla, Paper, Purpur, Fabric or Quilt, they land on a small island in the void and see the progress of the start.
3. When the server is up, the island hands them over. They do not press anything.

Forge and NeoForge players on 1.21.6 or later get a window with the progress instead, since their game checks its mods first. On 1.13 to 1.21.5 the login screen waits. Older versions are told to join again in a moment.

## What has to stay on

Something has to answer while the server sleeps. In Demand that is the agent, a small program on the machine that owns the address. If the server runs at home on a machine that is on anyway, the same machine answers. If it runs in the cloud, a tiny VPS can do it for all of your servers. This is called a [bridge](/guides/game-server-without-port-forwarding/).

## Going back to sleep

The agent counts players every 30 seconds. After ten minutes without anyone, the server saves and stops as if you had pressed Stop; you can change the time or turn it off. Then a backup goes to your storage.

## Keeping strangers from waking it

Scanners find open Minecraft ports within hours, and every knock would start the server. Under **Settings → Players joining** choose who counts:

- anyone,
- the whitelist, read from the server's own `whitelist.json` and `ops.json`,
- a list of names you write.

The others see that the server is asleep and starts only for players on its list.

## Setting it up

1. Install the panel with the command below and open the link it prints.
2. **New server → Minecraft**, then choose the program. Paper is a good default, 4 GB of memory is plenty for a few friends.
3. In the server's settings turn on **Start when a player joins**.
4. Give your friends the address on the server's page.

Playing with mods? See [modded Minecraft](/guides/modded-minecraft-server/).
