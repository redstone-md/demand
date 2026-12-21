import { Axe, Blocks, Crosshair, Factory, Gamepad2, Headphones, type LucideIcon } from "lucide-react";

export type Genre = "minecraft" | "survival" | "shooter" | "building" | "voice" | "other";

/** Shelves of the library in their order, each with its icon. */
export const GENRES: { id: Genre; icon: LucideIcon }[] = [
  { id: "minecraft", icon: Blocks },
  { id: "survival", icon: Axe },
  { id: "shooter", icon: Crosshair },
  { id: "building", icon: Factory },
  { id: "voice", icon: Headphones },
  { id: "other", icon: Gamepad2 },
];

// Eggs carry no genre, so it is read from the name; the first match wins.
const BY_NAME: [RegExp, Genre][] = [
  [/teamspeak|ts3|mumble|voice|discord/i, "voice"],
  [/minecraft|paper|spigot|bukkit|folia|forge|fabric|quilt|purpur|sponge|velocity|bungee|waterfall|nukkit|bedrock|pocketmine/i, "minecraft"],
  [/counter|cs2|csgo|garry|tf2|team fortress|insurgency|squad|arma|unturned|mordhau/i, "shooter"],
  [/factorio|satisfactory|openttd|terraria|starbound|eco\b|space engineers/i, "building"],
  [/rust|valheim|ark|dayz|conan|7 days|palworld|enshrouded|v rising|zomboid|the forest|don'?t starve/i, "survival"],
];

export const genreOf = (name: string): Genre => BY_NAME.find(([pattern]) => pattern.test(name))?.[1] ?? "other";
