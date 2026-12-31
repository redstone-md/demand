---
art: cloud
order: 6
title: "Free game server on Oracle Cloud: what really fits"
heading: "A free game server on Oracle Cloud: what really fits"
description: "What the Always Free machines of Oracle Cloud can run, which games work on ARM, why idle machines get reclaimed, and how to combine them with a PC at home."
---
Oracle Cloud has machines that stay free without a time limit. Its [documentation](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) lists, as of December 2026:

| Machine | Free amount |
|---|---|
| Ampere A1, ARM | 2 processor cores and 12 GB of memory in total, as one machine or two |
| E2.1.Micro, AMD | two machines with 1/8 of a core and 1 GB each |
| Disk | 200 GB for all of them together |

## What runs on the ARM machine

- **Minecraft** runs well, since Java does not care about the processor. 12 GB is enough for a medium modpack.
- **Other games** are mostly built for x86. Some work through the box64 emulator, slower than on a PC. Demand knows which ones offer it and does not place the others there.
- **Heavy games**, such as Rust or ARK, are better kept elsewhere.

## What the small ones are good for

1 GB is too little for a game, but plenty for the Demand panel or for a [bridge](/guides/game-server-without-port-forwarding/) that gives a server at home a public address and wakes it.

A setup that works: the bridge on a free machine, the games on your PC, and your cloud account as a spare for the evenings when the PC is off.

## Things to know before you rely on it

- **"Out of host capacity".** Free ARM machines are often gone in popular regions. Trying again later helps.
- **Idle machines can be reclaimed.** Oracle may take back a free machine when, over seven days, its processor, network and, on ARM, memory use all stay below 20%. Keep backups outside of it; Demand sends them to your own storage.
- **Two firewalls.** A port has to be open in the machine's own firewall and in the security list of its network.

## Several servers on one machine

12 GB does not hold four servers at once, but it holds four that take turns. When one is empty, Demand puts it to sleep to make room for the one somebody joins.
