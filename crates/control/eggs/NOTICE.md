# Built-in eggs

These eggs ship with Demand and are copied unchanged from their upstream repositories,
except those marked "changed", whose installers no longer worked, could not install an exact loader version, or
whose settings lacked what counting players needs:

- `dont-starve-together.json` takes its settings from `raw.githubusercontent.com`, not from GitHub's web page of them;
- `minecraft-bungeecord.json` follows the redirect to the download (`curl -L`);
- `minecraft-forge.json` and `minecraft-neoforge.json` know Minecraft versions numbered after the year and report an install that did not finish, and NeoForge also takes beta versions;
- `minecraft-quilt.json` takes a loader version, can install over an older one, reports a failed download, and asks for the EULA.
- `minecraft-fabric.json` can install over an older version and reports a failed download.
- `palworld.json` has the variables `REST_API_ENABLED` and `REST_API_PORT`, which its config parser already reads;
- `satisfactory.json` has the variable `SERVER_API_TOKEN`, which only Demand reads.

`minecraft-technic.json` is Demand's own: it installs the server files of any pack of the Technic platform.

Both repositories' eggs are MIT-licensed; the licence and copyright notices below apply to the files listed under them.
An admin changes a built-in egg by duplicating it in the console.

| File | Egg | Source |
|---|---|---|
| `7-days-to-die.json` | 7 Days To Die | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/7_days_to_die/egg-7-days-to-die.json) |
| `abiotic-factor.json` | Abiotic Factor | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/abiotic_factor/egg-pterodactyl-abiotic-factor.json) |
| `american-truck-simulator.json` | American Truck Simulator Dedicated Server | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/truck-simulator/american-truck-simulator/egg-american-truck-simulator-dedicated-server.json) |
| `among-us-impostor.json` | Among Us - Impostor Server | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/among_us/impostor_server/egg-among-us--impostor-server.json) |
| `archean.json` | Archean | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/archean/egg-archean.json) |
| `ark-survival-ascended.json` | ARK: Survival Ascended | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/ark_survival_ascended/egg-a-r-k--survival-ascended.json) |
| `ark-survival-evolved.json` | Ark: Survival Evolved | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/ark_survival_evolved/egg-ark--survival-evolved.json) |
| `arma-3.json` | Arma 3 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/arma/arma3/egg-arma3.json) |
| `arma-reforger.json` | Arma Reforger | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/arma/arma_reforger/egg-pterodactyl-arma-reforger.json) |
| `assaultcube.json` | AssaultCube | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/cubeengine/assaultcube/egg-assault-cube.json) |
| `assetto-corsa.json` | Assetto Corsa | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/assetto_corsa/egg-assetto-corsa.json) |
| `assetto-corsa-freeroam.json` | Assetto Corsa (Freeroam + AI) | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/assetto_corsa/egg-assetto-corsa--freeroam--a-i.json) |
| `astro-colony.json` | Astro Colony | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/astro_colony/egg-astro-colony.json) |
| `astroneer.json` | Astroneer Dedicated Server | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/astroneer/egg-astroneer-dedicated-server.json) |
| `avorion.json` | Avorion | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/avorion/egg-avorion.json) |
| `barotrauma.json` | Barotrauma | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/barotrauma/egg-barotrauma.json) |
| `beammp.json` | BeamMP Servers | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/beamng/beammp/egg-beam-m-p-servers.json) |
| `black-mesa.json` | Black Mesa | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/black_mesa/egg-black-mesa.json) |
| `brickadia.json` | Brickadia | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/brickadia/egg-brickadia.json) |
| `classicube.json` | ClassiCube(MGC) | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/classicube/mcgalaxy/egg-classi-cube--m-g-c.json) |
| `clone-hero.json` | Clone Hero | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/clone_hero/egg-clone-hero.json) |
| `colony-survival.json` | Colony Survival | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/colony_survival/egg-colony-survival.json) |
| `core-keeper.json` | Core Keeper | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/core_keeper/egg-core-keeper.json) |
| `counter-strike-2.json` | Counter-Strike 2 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/counter_strike/counter_strike_2/egg-pterodactyl-counter--strike2.json) |
| `counter-strike-source.json` | Counter-Strike: Source | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/counter_strike/counter_strike_source/egg-pterodactyl-counter--strike--source.json) |
| `cryofall.json` | CryoFall | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/cryofall/egg-cryo-fall.json) |
| `cubic-odyssey.json` | Cubic Odyssey | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/cubic_odyssey/egg-cubic-odyssey.json) |
| `custom-hlds-engine-game.json` | Custom HLDS Engine Game | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/hlds_server/vanilla/egg-custom-h-l-d-s-engine-game.json) |
| `custom-rehlds-engine-game.json` | Custom ReHLDS Engine Game | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/hlds_server/rehlds/egg-custom-re-h-l-d-s-engine-game.json) |
| `custom-source-engine-game.json` | Custom Source Engine Game | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/source-engine/egg-custom-source-engine-game.json) |
| `dayz.json` | DayZ | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/dayz/egg-day-z.json) |
| `ddracenetwork.json` | DDRaceNetwork | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/ddracenetwork/egg-d-d-race-network.json) |
| `dont-starve-together.json` | Don't Starve Together (changed) | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/dont_starve/egg-don-t-starve-together.json) |
| `eco.json` | Eco | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/eco/egg-eco.json) |
| `empyrion-galactic-survival.json` | Empyrion: Galactic Survival | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/empyrion/egg-empyrion--galactic-survival.json) |
| `enshrouded.json` | Enshrouded | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/enshrouded/egg-pterodactyl-enshrouded.json) |
| `et-legacy.json` | ET Legacy | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/wolfenstein_enemy_territory/etlegacy/egg-e-t-legacy.json) |
| `euro-truck-simulator-2.json` | Euro Truck Simulator 2 Dedicated server | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/truck-simulator/euro-truck-simulator2/egg-euro-truck-simulator2-dedicated-server.json) |
| `factorio.json` | Factorio | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/factorio/factorio/egg-pterodactyl-factorio.json) |
| `fistful-of-frags.json` | Fof | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/fof/egg-fof.json) |
| `fivem.json` | FiveM | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/gta/fivem/egg-five-m.json) |
| `foundry.json` | Foundry | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/foundry/egg-foundry.json) |
| `foundry-vtt.json` | Foundry VTT | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/foundry_vtt/egg-foundry-v-t-t.json) |
| `frozen-flame.json` | Frozen Flame | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/frozen_flame/egg-frozen-flame.json) |
| `garrys-mod.json` | Garry's Mod - Reworked | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/gmod/egg-pterodactyl-garry-s-mod--reworked.json) |
| `ground-branch.json` | Ground Branch | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/ground_branch/egg-ground-branch.json) |
| `holdfast.json` | Holdfast NaW | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/holdfast/egg-holdfast-na-w.json) |
| `humanitz.json` | HumanitZ | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/humanitz/egg-humanit-z.json) |
| `hurtworld.json` | Hurtworld | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/hurtworld/egg-hurtworld.json) |
| `insurgency.json` | Insurgency | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/source-engine/egg-insurgency.json) |
| `insurgency-sandstorm.json` | Insurgency: Sandstorm | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/insurgency_sandstorm/egg-insurgency--sandstorm.json) |
| `iosoccer.json` | Iosoccer server | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/iosoccer/egg-iosoccer-server.json) |
| `kerbal-space-program-dmp.json` | KSP DMP | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/ksp/egg-k-s-p-d-m-p.json) |
| `killing-floor-2.json` | Killing Floor 2 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/killing_floor_2/egg-killing-floor2.json) |
| `left-4-dead.json` | Left 4 Dead | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/left4dead/egg-left4-dead.json) |
| `left-4-dead-2.json` | Left 4 Dead 2 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/left4dead_2/egg-left4-dead2.json) |
| `longvinter.json` | Longvinter | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/longvinter/egg-longvinter.json) |
| `midnight-ghost-hunt.json` | Midnight Ghost Hunt | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/midnight_ghost_hunt/egg-midnight-ghost-hunt.json) |
| `mindustry.json` | Mindustry | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/mindustry/egg-mindustry.json) |
| `minecraft-attack-of-the-b-team.json` | Attack of the B-Team | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/attack-of-the-bteam/egg-attack-of-the-b--team.json) |
| `minecraft-bedrock.json` | Vanilla Bedrock | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/bedrock/bedrock/egg-vanilla-bedrock.json) |
| `minecraft-blightfall.json` | Blightfall | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/blightfall/egg-blightfall.json) |
| `minecraft-bungeecord.json` | Bungeecord (changed) | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/database/Seeders/eggs/minecraft/egg-bungeecord.json) |
| `minecraft-cuberite.json` | Cuberite | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/cuberite/egg-cuberite.json) |
| `minecraft-curseforge-generic.json` | CurseForge Generic | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/curseforge/egg-pterodactyl-curse-forge-generic.json) |
| `minecraft-fabric.json` | Fabric (changed) | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/fabric/egg-pterodactyl-fabric.json) |
| `minecraft-forge.json` | Forge Minecraft (changed) | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/minecraft/egg-forge-minecraft.json) |
| `minecraft-ftb.json` | FTB Server | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/ftb/egg-f-t-b-server.json) |
| `minecraft-ketting.json` | Ketting | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/ketting/egg-ketting.json) |
| `minecraft-limbo.json` | Limbo | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/limbo/egg-limbo.json) |
| `minecraft-modrinth-generic.json` | Modrinth Generic | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/modrinth/egg-modrinth-generic.json) |
| `minecraft-neoforge.json` | NeoForge (changed) | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/neoforge/egg-neo-forge.json) |
| `minecraft-paper.json` | Paper | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/minecraft/egg-paper.json) |
| `minecraft-purpur.json` | Purpur | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/purpur/egg-pterodactyl-purpur.json) |
| `minecraft-purpur-geyser.json` | Purpur-Geyser-Floodgate | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/crossplay/purpur-geysermc-floodgate/egg-purpur--geyser--floodgate.json) |
| `minecraft-quilt.json` | Quilt (changed) | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/quilt/egg-pterodactyl-quilt.json) |
| `minecraft-spigot.json` | Spigot | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/spigot/egg-pterodactyl-spigot.json) |
| `minecraft-tekkit.json` | Tekkit | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/Tekkit/egg-tekkit.json) |
| `minecraft-tekkit-2.json` | Tekkit 2 | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/Tekkit-2/egg-tekkit2.json) |
| `minecraft-tekkit-classic.json` | Tekkit Classic | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/tekkit-classic/egg-tekkit-classic.json) |
| `minecraft-tekkit-legends.json` | Tekkit Legends | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/tekkit-legends/egg-tekkit-legends.json) |
| `minecraft-tekkit-smp.json` | Tekkit SMP | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/tekkit-smp/egg-tekkit-smp.json) |
| `minecraft-the-1-12-2-pack.json` | The 1.12.2 Pack | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/the-1-12-2-pack/egg-the1-12-2-pack.json) |
| `minecraft-the-1-7-10-pack.json` | The 1.7.10 Pack | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/java/technic/the-1-7-10-pack/egg-the1-7-10-pack.json) |
| `minecraft-vanilla.json` | Vanilla Minecraft | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/minecraft/egg-vanilla-minecraft.json) |
| `minecraft-velocity.json` | Velocity | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/proxy/java/velocity/egg-velocity.json) |
| `minecraft-viaproxy.json` | ViaProxy | [pelican-eggs/minecraft](https://github.com/pelican-eggs/minecraft/blob/761d916/proxy/java/viaproxy/egg-via-proxy.json) |
| `minetest.json` | Minetest | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/minetest/egg-minetest.json) |
| `mordhau.json` | Mordhau | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/mordhau/egg-mordhau.json) |
| `multi-theft-auto.json` | Multi Theft Auto | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/gta/mtasa/egg-multi-theft-auto.json) |
| `mumble.json` | Mumble Server | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/voice-servers/egg-mumble-server.json) |
| `myth-of-empires.json` | Myth of Empires | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/myth_of_empires/egg-myth-of-empires.json) |
| `nazi-zombies-portable.json` | Nazi Zombies: Portable | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/nazi_zombies_portable/egg-nazi-zombies-portable.json) |
| `necesse.json` | Necesse | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/necesse/egg-necesse.json) |
| `neverwinter-nights-enhanced-edition.json` | Neverwinter Nights: Enhanced Edition | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/neverwinter_nights_ee/egg-neverwinter-nights--enhanced-edition.json) |
| `night-of-the-dead.json` | Night Of The Dead | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/night_of_the_dead/egg-night-of-the-dead.json) |
| `nightingale.json` | Nightingale | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/nightingale/egg-nightingale.json) |
| `no-more-room-in-hell.json` | nmrih | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/nmrih/egg-nmrih.json) |
| `no-one-survived.json` | No One Survived | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/no_one_survived/egg-no-one-survived.json) |
| `nova-life-amboise.json` | Nova-Life: Amboise | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/novalife_amboise/egg-nova--life--amboise.json) |
| `openmp.json` | OpenMP | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/gta/openmp/egg-open-m-p.json) |
| `openra.json` | OpenRA | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/openra/openra_red_alert/egg-open-r-a.json) |
| `openra-dune2000.json` | OpenRA - Dune2000 | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/openra/openra_dune2000/egg-open-r-a--dune2000.json) |
| `openra-tiberian-dawn.json` | OpenRA - Tiberian Dawn | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/openra/openra_tiberian_dawn/egg-open-r-a--tiberian-dawn.json) |
| `openrct2.json` | OpenRCT2 | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/openrct2/egg-pterodactyl-open-r-c-t2.json) |
| `openttd.json` | OpenTTD | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/openttd/egg-open-t-t-d-server.json) |
| `operation-harsh-doorstop.json` | Operation Harsh Doorstop | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/operation_harsh_doorstop/egg-operation-harsh-doorstop.json) |
| `palworld.json` | Palworld (changed) | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/palworld/egg-pterodactyl-palworld.json) |
| `path-of-titans.json` | Path Of Titans | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/path_of_titans/egg-path-of-titans.json) |
| `pavlov-vr.json` | Pavlov VR | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/pavlov_vr/egg-pavlov-v-r.json) |
| `pixark.json` | PixARK | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/pixark/egg-pix-a-r-k.json) |
| `plains-of-pain.json` | Plains of Pain | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/plains_of_pain/egg-plains-of-pain.json) |
| `post-scriptum.json` | Post Scriptum | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/post_scriptum/egg-post-scriptum.json) |
| `project-zomboid.json` | Project Zomboid | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/project_zomboid/egg-project-zomboid.json) |
| `puck.json` | Puck | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/puck/egg-puck.json) |
| `qanga.json` | QANGA | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/qanga/egg-q-a-n-g-a.json) |
| `quake-live.json` | Quake Live | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/quake_live/egg-quake-live.json) |
| `redm.json` | RedM | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/rdr/redm/egg-red-m.json) |
| `resonite.json` | Resonite | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/resonite/egg-resonite.json) |
| `rimworld-together.json` | Rimworld Together | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/rimworld/together/egg-rimworld-together.json) |
| `rising-world.json` | Rising World Unity | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/rising_world/unity/egg-rising-world-unity.json) |
| `risk-of-rain-2.json` | Risk of Rain 2 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/risk_of_rain_2/egg-risk-of-rain2.json) |
| `runescape-dragonwilds.json` | RuneScape: Dragonwilds | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/runescape_dragonwilds/egg-pterodactyl-runescape-dragonwilds.json) |
| `rust.json` | Rust | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/rust/egg-rust.json) |
| `satisfactory.json` | Satisfactory (changed) | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/satisfactory/egg-satisfactory.json) |
| `scp-secret-laboratory.json` | SCP:SL | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/scpsl/dedicated/egg-s-c-p--s-l.json) |
| `single-player-tarkov.json` | Single Player Tarkov | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/eft/spt/egg-single-player-tarkov.json) |
| `skyrim-together.json` | SkyrimTogether | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/skyrim_together/egg-skyrim-together.json) |
| `smalland-survive-the-wilds.json` | Smalland: Survive the Wilds | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/smalland_survive_the_wilds/egg-smalland--survive-the-wilds.json) |
| `solace-crafting.json` | Solace Crafting | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/solace_crafting/egg-solace-crafting.json) |
| `soldat.json` | Soldat | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/soldat/egg-soldat.json) |
| `sons-of-the-forest.json` | Sons Of The Forest | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/sonsoftheforest/egg-sons-of-the-forest.json) |
| `soulmask.json` | Soulmask | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/soulmask/egg-pterodactyl-soulmask.json) |
| `sourcecoop.json` | SourceCoop | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/sourcecoop/egg-source-coop.json) |
| `space-engineers.json` | Space Engineers | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/space_engineers/default/egg-space-engineers.json) |
| `space-engineers-torch.json` | Space Engineers - Torch Server | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/space_engineers/torch/egg-pterodactyl-space-engineers--torch-server.json) |
| `space-station-14.json` | Space Station 14 | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/spacestation_14/egg-spacestation14.json) |
| `squad.json` | Squad | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/squad/egg-squad.json) |
| `starbound.json` | Starbound | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/starbound/egg-starbound.json) |
| `starrupture.json` | StarRupture | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/star_rupture/egg-star-rupture.json) |
| `stationeers.json` | Stationeers | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/stationeers/stationeers_vanilla/egg-stationeers.json) |
| `stationeers-bepinex.json` | Stationeers (BepInEx) | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/stationeers/stationeers_bepinex/egg-stationeers--bep-in-ex.json) |
| `stormworks-build-and-rescue.json` | Stormworks: Build and Rescue | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/stormworks/egg-stormworks--build-and-rescue.json) |
| `subnautica.json` | Subnautica | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/subnautica_nitrox_mod/egg-subnautica.json) |
| `sven-co-op.json` | Sven Co-op | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/svencoop/egg-sven-co-op.json) |
| `swords-n-magic-and-stuff.json` | Swords 'n Magic and Stuff | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/swords_%27n_Magic_and_Stuff/egg-pterodactyl-swords-n-magic-and-stuff.json) |
| `team-fortress-2.json` | Team Fortress 2 | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/source-engine/egg-team-fortress2.json) |
| `teamspeak-6.json` | TeamSpeak 6 | [pelican-eggs/voice](https://github.com/pelican-eggs/voice/blob/b25c93a/teamspeak/ts6/egg-pterodactyl-teamspeak6.json) |
| `teamspeak3.json` | Teamspeak3 Server | [pterodactyl/panel](https://github.com/pterodactyl/panel/blob/b75bb88/database/Seeders/eggs/voice-servers/egg-teamspeak3-server.json) |
| `terraria.json` | Terraria Vanilla | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/terraria/vanilla/egg-terraria-vanilla.json) |
| `terraria-tmodloader.json` | tModloader | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/terraria/tmodloader/egg-t-modloader.json) |
| `terraria-tshock.json` | tshock | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/terraria/tshock/egg-tshock.json) |
| `terratech-worlds.json` | TerraTech Worlds | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/terratech_worlds/egg-terra-tech-worlds.json) |
| `the-bus.json` | The Bus | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/the_bus/egg-the-bus.json) |
| `the-forest.json` | The Forest | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/the_forest/egg-the-forest.json) |
| `the-front.json` | The Front | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/thefront/egg-the-front.json) |
| `the-isle.json` | The Isle | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/the_isle/evrima/egg-the-isle.json) |
| `the-lord-of-the-rings-return-to-moria.json` | The Lord of the Rings: Return to Moria | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/lotr_moria/egg-the-lord-of-the-rings-return-to-moria.json) |
| `the-ship-murder-party.json` | The Ship: Murder Party | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/the_ship/egg-pterodactyl-the-ship.json) |
| `trackmania.json` | Trackmania (2020) | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/trackmania2020/egg-trackmania2020.json) |
| `unturned.json` | Unturned | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/unturned/egg-unturned.json) |
| `v-rising.json` | V Rising | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/v_rising/v_rising_vanilla/egg-v-rising.json) |
| `v-rising-bepinex.json` | V Rising BepInEx | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/v_rising/v_rising_bepinex/egg-v-rising-bep-in-ex.json) |
| `valheim.json` | Valheim | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/0547150/valheim/valheim_vanilla/egg-valheim.json) |
| `valheim-bepinex.json` | Valheim BepINex | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/valheim/valheim_bepinex/egg-pterodactyl-valheim-bep-i-nex.json) |
| `valheim-plus.json` | Valheim Plus Mod | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/valheim/valheim_plus/egg-valheim-plus-mod.json) |
| `veloren.json` | Veloren | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/veloren/egg-veloren.json) |
| `venice-unleashed.json` | Venice Unleashed | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/venice_unleashed/egg-pterodactyl-venice-unleashed.json) |
| `vintage-story.json` | Vintage Story | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/vintage_story/egg-vintage-story.json) |
| `voyagers-of-nera.json` | Voyagers of Nera | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/voyagers_of_nera/egg-voyagers-of-nera.json) |
| `windrose.json` | Windrose | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/windrose/egg-windrose.json) |
| `wreckfest-2.json` | Wreckfest 2 | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/wreckfest_2/egg-pterodactyl-wreckfest2.json) |
| `wurm-unlimited.json` | Wurm Unlimited | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/wurm_unlimited/egg-wurm-unlimited.json) |
| `xonotic.json` | Xonotic | [pelican-eggs/games-standalone](https://github.com/pelican-eggs/games-standalone/blob/b83e67b/xonotic/egg-xonotic.json) |
| `zombie-survival-game-online.json` | Zombie Survival Game Online | [pelican-eggs/games-steamcmd](https://github.com/pelican-eggs/games-steamcmd/blob/3cb272c/zombie_survival_game_online/egg-zombie-survival-game-online.json) |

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
