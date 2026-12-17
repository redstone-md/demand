# 0002. Use Pterodactyl and Pelican eggs as the game format

- Status: accepted
- Date: 2026-12-17

## Context
Demand must host Minecraft, modded Minecraft, SteamCMD games, voice servers
and anything else. Writing a template per game does not scale.

## Decision
Eggs (`PTDL_v2`, `PLCN_v1`–`PLCN_v3`) are the native format, with the Wings
container layout. On-demand data that eggs lack (player query, idle time, save
commands, machine size, wake) goes into a separate overlay keyed by the egg
UUID. Eggs are not forked.

## Consequences
- Hundreds of MIT-licensed eggs work from day one and update upstream.
- The agent must reproduce Wings behaviour: config parsers, placeholders,
  install scripts, features.
- Overlays are maintained by Demand for popular games; others fall back to
  defaults by tag.
