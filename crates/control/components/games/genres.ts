import { Axe, Crosshair, Factory, Flag, Gamepad2, Headphones, Map as MapIcon, Swords, type LucideIcon } from "lucide-react";

export type Genre = "survival" | "shooter" | "building" | "adventure" | "strategy" | "driving" | "voice" | "other";

/** Shelves of the library in their order, each with its icon. */
export const GENRES: { id: Genre; icon: LucideIcon }[] = [
  { id: "survival", icon: Axe },
  { id: "building", icon: Factory },
  { id: "shooter", icon: Crosshair },
  { id: "adventure", icon: Swords },
  { id: "strategy", icon: MapIcon },
  { id: "driving", icon: Flag },
  { id: "voice", icon: Headphones },
  { id: "other", icon: Gamepad2 },
];

const any = (...names: string[]) => new RegExp(`(?<![a-z])(?:${names.join("|")})`, "i");

// Eggs carry no genre, so it is read from the start of a word in the game's name; the first match wins.
const BY_NAME: [RegExp, Genre][] = [
  [
    any(
      "teamspeak", "ts3", "mumble", "voice", "discord", "jamulus",
    ),
    "voice",
  ],
  [
    any(
      "beam(ng|mp)", "assetto", "automobilista", "supertuxkart", "kissmp", "trackmania", "wreckfest",
      "(euro|american) truck", "the bus", "iosoccer", "puck\\b",
    ),
    "driving",
  ],
  [
    any(
      "openra\\b", "freeciv", "unciv", "warzone 2100", "megamek", "nebulous", "the riftbreaker",
    ),
    "strategy",
  ],
  [
    any(
      "counter", "cs2", "csgo", "garry", "tf2", "team fortress", "insurgency", "squad", "arma\\b", "unturned",
      "mordhau", "left 4 dead", "half-life", "black mesa", "source", "custom (source|re)?hlds", "sven co",
      "fistful", "no more room", "quake", "killing floor", "ground branch", "pavlov", "operation harsh",
      "post scriptum", "holdfast", "venice", "et legacy", "xonotic", "cs2d", "day of (defeat|infamy)",
      "alien swarm", "brainbread", "chivalry", "codename cure", "double action", "empires mod", "exfil", "fof\\b",
      "hypersomnia", "military conflict", "natural selection", "nmrih", "nuclear option", "odamex", "zandronum",
      "openarena", "pirates, vikings", "red eclipse", "cube 2", "stormforge", "teeworlds", "the ship",
      "unvanquished", "urban terror", "warfork", "world of padman", "zombie panic", "armagetron", "bzflag",
      "soldat", "assaultcube", "nazi zombies", "single player tarkov", "midnight ghost", "scp", "ddrace",
      "contagion\\b", "medal of honor", "mohaa", "just cause",
    ),
    "shooter",
  ],
  [
    any(
      "minecraft", "factorio", "satisfactory", "openttd", "terraria", "starbound", "eco\\b", "space engineers",
      "avorion", "archean", "astro colony", "astroneer", "brickadia", "classicube", "colony survival",
      "core keeper", "cubic odyssey", "empyrion", "foundry$", "mindustry", "minetest", "luanti", "necesse",
      "openrct2", "qanga", "stationeers", "stormworks", "starrupture", "terratech", "vintage story", "veloren",
      "kerbal", "ksp", "rising world", "solace crafting", "rimworld", "alchemy factory", "desynced", "sapiens",
      "starmade", "romestead", "hytale",
    ),
    "building",
  ],
  [
    any(
      "skyrim", "neverwinter", "the lord of the rings", "risk of rain", "runescape", "barotrauma", "swords",
      "wurm", "windrose", "voyagers", "nightingale", "frozen flame", "foundry vtt", "space station",
      "day of dragons", "echoes of elysium", "tes3mp", "sonic robo", "mount & blade",
    ),
    "adventure",
  ],
  [
    any(
      "rust\\b", "valheim", "ark\\b", "dayz", "conan", "7 days", "palworld", "enshrouded", "v rising",
      "project zomboid", "zombie", "the forest", "sons of", "don'?t starve", "abiotic", "cryofall", "humanitz",
      "hurtworld", "icarus", "longvinter", "myth of empires", "night of the dead", "no one survived",
      "path of titans", "pixark", "plains of pain", "smalland", "soulmask", "subnautica", "the front", "the isle",
      "aska\\b", "craftopia", "deadpoly", "one hour one life", "renown", "scum\\b", "ships at sea", "subsistence",
      "survive the nights", "vein\\b", "sunkenland",
    ),
    "survival",
  ],
];

export const genreOf = (name: string): Genre => BY_NAME.find(([pattern]) => pattern.test(name))?.[1] ?? "other";

/** The icon of the game's genre. */
export const genreIcon = (name: string): LucideIcon => GENRES.find(({ id }) => id === genreOf(name))?.icon ?? Gamepad2;
