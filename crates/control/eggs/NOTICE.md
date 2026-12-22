# Built-in eggs

These eggs ship with Demand and are copied unchanged from their upstream repositories.
Both are MIT-licensed; the licence and copyright notices below apply to the files listed under them.
An admin changes a built-in egg by duplicating it in the console.

| File | Egg | Source |
|---|---|---|
| `7-days-to-die.json` | 7 Days To Die | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/7_days_to_die/egg-7-days-to-die.json) |
| `ark-survival-ascended.json` | ARK: Survival Ascended | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/ark_survival_ascended/egg-a-r-k--survival-ascended.json) |
| `counter-strike-2.json` | Counter-Strike 2 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/counter_strike/counter_strike_2/egg-pterodactyl-counter--strike2.json) |
| `enshrouded.json` | Enshrouded | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/enshrouded/egg-pterodactyl-enshrouded.json) |
| `factorio.json` | Factorio | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/factorio/factorio/egg-pterodactyl-factorio.json) |
| `garrys-mod.json` | Garry's Mod - Reworked | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/gmod/egg-pterodactyl-garry-s-mod--reworked.json) |
| `minecraft-bedrock.json` | Vanilla Bedrock | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/bedrock/bedrock/egg-vanilla-bedrock.json) |
| `minecraft-fabric.json` | Fabric | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/fabric/egg-pterodactyl-fabric.json) |
| `minecraft-forge.json` | Forge Minecraft | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/minecraft/egg-forge-minecraft.json) |
| `minecraft-neoforge.json` | NeoForge | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/neoforge/egg-neo-forge.json) |
| `minecraft-paper.json` | Paper | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/minecraft/egg-paper.json) |
| `minecraft-purpur.json` | Purpur | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/purpur/egg-pterodactyl-purpur.json) |
| `minecraft-vanilla.json` | Vanilla Minecraft | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/minecraft/egg-vanilla-minecraft.json) |
| `minecraft-velocity.json` | Velocity | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/proxy/java/velocity/egg-velocity.json) |
| `mumble.json` | Mumble Server | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/voice-servers/egg-mumble-server.json) |
| `palworld.json` | Palworld | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/palworld/egg-pterodactyl-palworld.json) |
| `project-zomboid.json` | Project Zomboid | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/project_zomboid/egg-project-zomboid.json) |
| `rust.json` | Rust | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/rust/egg-rust.json) |
| `satisfactory.json` | Satisfactory | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/satisfactory/egg-satisfactory.json) |
| `teamspeak3.json` | Teamspeak3 Server | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/voice-servers/egg-teamspeak3-server.json) |
| `terraria.json` | Terraria Vanilla | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/terraria/vanilla/egg-terraria-vanilla.json) |
| `terraria-tmodloader.json` | tModloader | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/terraria/tmodloader/egg-t-modloader.json) |
| `unturned.json` | Unturned | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/unturned/egg-unturned.json) |
| `v-rising.json` | V Rising | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/v_rising/v_rising_vanilla/egg-v-rising.json) |
| `valheim.json` | Valheim | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/valheim/valheim_vanilla/egg-valheim.json) |

To update an egg, copy the newer upstream file over it and run `cargo test -p demand-control builtin`.

## pterodactyl/panel

MIT License. Copyright © Dane Everitt <dane@daneeveritt.com> and contributors.

## pelican-eggs

MIT License. Copyright (c) 2018 and 2024 Michael Parker <parker@parkervcp.com> and Contributors.

## MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
