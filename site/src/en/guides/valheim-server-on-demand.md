---
art: fjord
order: 4
title: "Valheim dedicated server that sleeps when empty"
heading: "A Valheim server that sleeps when nobody is on"
description: "Host a dedicated Valheim world that wakes when a friend connects and is backed up after every session, and why crossplay changes how it wakes."
---
On its own, a Valheim world exists only while the person who made it is playing. A dedicated server fixes that, and then runs day and night for a few evenings a week.

## Waking the world

Valheim connects through Steam's own network sockets. The agent on your address answers the first packets, reads the SteamID of whoever is connecting, and starts the server if they are on your list. The game cannot show them a message at that point: the first attempt times out, and they connect again when the server is up.

## Crossplay

With crossplay on, players reach the server through PlayFab and not through its port. Nothing knocks on your machine, so a join cannot wake it. You have two choices:

- crossplay off, everybody plays from Steam, and joining starts the server;
- crossplay on, and somebody presses **Start** in the panel first. You can invite friends with only that right.

## Ports and memory

Valheim uses UDP 2456 and the port after it. 4 GB of memory is a comfortable start for a small group; a world with many large bases wants more.

## Mods

The catalogue has Valheim with BepInEx and with Valheim Plus beside the plain game. Most mods have to be installed by every player as well.

## The world is backed up

After every stop the world goes to your storage as an encrypted snapshot, for example to Google Drive or S3. Older ones are kept too, so a troll raid that went badly can be undone. About once a week Demand restores the newest backup on trial and compares every file.
