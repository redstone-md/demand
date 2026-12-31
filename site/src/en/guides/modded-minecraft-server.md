---
art: mine
order: 2
title: "Host a modded Minecraft server: modpacks without manual setup"
heading: "A modded Minecraft server without the manual work"
description: "Install a CurseForge, Modrinth, FTB or Technic modpack as a server, deal with mods that crash it, and give friends a way to join with the same mods."
---
Setting up a modpack by hand means finding the right loader version, the right Java, deleting client-only mods one crash at a time, and explaining all of it to your friends. Each of those steps can be done by a program.

## From a pack to a server

In **New server → Minecraft → Packs** search Modrinth, CurseForge, FTB and Technic at once, or upload an `.mrpack` file. The pack decides the loader, its exact version, the Minecraft version and the Java image. You choose a name and the memory.

Some authors on CurseForge do not allow other programs to download their mods. Demand marks those packs before you start, and names the files to add by hand.

## How much memory

| Pack | Memory to start with |
|---|---|
| Light, up to about 50 mods | 4 GB |
| Medium, 100 to 200 mods | 6 to 8 GB |
| Large, 250 mods and more | 8 to 12 GB |

These are rough starting points. The server's page shows what it really uses, so you can correct them after the first evening.

## A mod that crashes the server

Packs made for players contain mods that only make sense on a player's screen: menus, minimaps, shaders. On a server some of them crash it at start. Demand leaves out the ones the pack marks, reads the crash report of the rest, switches the guilty mod off and starts again. The page of the server lists what was switched off. A mod that others need, or that the world already uses, stays on, and the decision is yours.

## Friends need the same mods

Either everybody installs the same pack in their own launcher, or you give them [Relic](https://github.com/redstone-md/relic), a launcher that connects to your panel. They press Play, and it installs the game, Java and exactly the mods of that server.

## A big pack and a sleeping server

A large pack can take several minutes to start. A joining player sees the progress and waits; on Minecraft 1.21.6 and later that is a window, on older ones the login screen. More in [how joining starts a server](/guides/minecraft-server-on-demand/).
