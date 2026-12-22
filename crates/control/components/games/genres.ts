import { Axe, Crosshair, Factory, Flag, Gamepad2, Headphones, Swords, type LucideIcon } from "lucide-react";

export type Genre = "survival" | "shooter" | "building" | "adventure" | "driving" | "voice" | "other";

/** Shelves of the library in their order, each with its icon. */
export const GENRES: { id: Genre; icon: LucideIcon }[] = [
  { id: "survival", icon: Axe },
  { id: "building", icon: Factory },
  { id: "shooter", icon: Crosshair },
  { id: "adventure", icon: Swords },
  { id: "driving", icon: Flag },
  { id: "voice", icon: Headphones },
  { id: "other", icon: Gamepad2 },
];

const any = (...names: string[]) => new RegExp(`(?<![a-z])(?:${names.join("|")})`, "i");

// Eggs carry no genre, so it is read from the start of a word in the game's name; the first match wins.
const BY_NAME: [RegExp, Genre][] = [
  [any("teamspeak", "ts3", "mumble", "voice", "discord"), "voice"],
  [any("beam(ng|mp)", "assetto", "trackmania", "wreckfest", "(euro|american) truck", "the bus", "iosoccer", "puck\\b"), "driving"],
  [
    any(
      ...["counter", "cs2", "csgo", "garry", "tf2", "team fortress", "insurgency", "squad", "arma\\b", "unturned", "mordhau"],
      ...["left 4 dead", "half-life", "black mesa", "source", "custom (source|re)?hlds", "sven co", "fistful", "no more room", "quake"],
      ...["killing floor", "ground branch", "pavlov", "operation harsh", "post scriptum", "holdfast", "venice", "et legacy", "xonotic"],
      ...["soldat", "assaultcube", "nazi zombies", "single player tarkov", "midnight ghost", "scp", "ddrace"],
    ),
    "shooter",
  ],
  [
    any(
      ...["minecraft", "factorio", "satisfactory", "openttd", "terraria", "starbound", "eco\\b", "space engineers", "avorion"],
      ...["archean", "astro colony", "astroneer", "brickadia", "classicube", "colony survival", "core keeper", "cubic odyssey"],
      ...["empyrion", "foundry$", "mindustry", "minetest", "luanti", "necesse", "openrct2", "qanga", "stationeers", "stormworks"],
      ...["starrupture", "terratech", "vintage story", "veloren", "kerbal", "ksp", "rising world", "solace crafting", "rimworld"],
    ),
    "building",
  ],
  [
    any(
      ...["skyrim", "neverwinter", "the lord of the rings", "risk of rain", "runescape", "barotrauma", "swords"],
      ...["wurm", "windrose", "voyagers", "nightingale", "frozen flame", "foundry vtt", "openra", "space station"],
    ),
    "adventure",
  ],
  [
    any(
      ...["rust\\b", "valheim", "ark\\b", "dayz", "conan", "7 days", "palworld", "enshrouded", "v rising", "project zomboid", "zombie"],
      ...["the forest", "sons of", "don'?t starve", "abiotic", "cryofall", "humanitz", "hurtworld", "icarus", "longvinter"],
      ...["myth of empires", "night of the dead", "no one survived", "path of titans", "pixark", "plains of pain", "smalland"],
      ...["soulmask", "subnautica", "the front", "the isle"],
    ),
    "survival",
  ],
];

export const genreOf = (name: string): Genre => BY_NAME.find(([pattern]) => pattern.test(name))?.[1] ?? "other";

/** The icon of the game's genre. */
export const genreIcon = (name: string): LucideIcon => GENRES.find(({ id }) => id === genreOf(name))?.icon ?? Gamepad2;
