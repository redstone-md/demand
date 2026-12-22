import { Gauge, Gamepad2, ListTree, Mountain, Network, ShieldCheck, TableProperties, type LucideIcon } from "lucide-react";

import type { Messages } from "@/lib/i18n/messages";

type PropertyMessages = Messages["properties"];
/** Message ids of fields and select options. */
export type FieldId = keyof PropertyMessages["fields"];
export type OptionId = keyof PropertyMessages["options"];
export type SectionId = keyof PropertyMessages["sections"];

/** How a key is edited. `secret` is a masked text field. */
export type FieldKind = "switch" | "number" | "select" | "text" | "motd" | "seed" | "secret";

export interface FieldDef {
  key: string;
  kind: FieldKind;
  section: SectionId;
  /** The vanilla default, shown while the file lacks the key. */
  fallback: string;
  min?: number;
  max?: number;
  options?: readonly string[];
  /** Older spellings of `options`, shown instead when the file holds one of them. */
  legacy?: readonly string[];
  /** Newer versions moved the key to this game rule; absent from a written file means it moved. */
  gamerule?: string;
  /** Only some versions have the key: a written file without it means this one has not. */
  versioned?: boolean;
}

/** The sections of the page, in the order of its list. */
export const SECTIONS: readonly { id: SectionId; icon: LucideIcon }[] = [
  { id: "listing", icon: ListTree },
  { id: "play", icon: Gamepad2 },
  { id: "world", icon: Mountain },
  { id: "distance", icon: Gauge },
  { id: "access", icon: ShieldCheck },
  { id: "network", icon: Network },
  { id: "other", icon: TableProperties },
];

const INT_MAX = 2147483647;
type Extra = Partial<Pick<FieldDef, "gamerule" | "versioned">>;
type Entry = Omit<FieldDef, "section">;
const toggle = (key: string, fallback: boolean, extra?: Extra): Entry => ({ key, kind: "switch", fallback: String(fallback), ...extra });
const number = (key: string, fallback: number, min: number, max: number, extra?: Extra): Entry => ({ key, kind: "number", fallback: String(fallback), min, max, ...extra });
const text = (key: string, kind: FieldKind = "text", fallback = "", extra?: Extra): Entry => ({ key, kind, fallback, ...extra });
const newer = { versioned: true };

/** Typed keys per section; every key not listed here is in the table of the last one. Defaults are vanilla's. */
const TYPED: Record<Exclude<SectionId, "other">, Entry[]> = {
  listing: [text("motd", "motd", "A Minecraft Server"), number("max-players", 20, 0, INT_MAX), toggle("enable-status", true), toggle("hide-online-players", false, newer)],
  play: [
    { key: "difficulty", kind: "select", fallback: "easy", options: ["peaceful", "easy", "normal", "hard"] },
    { key: "gamemode", kind: "select", fallback: "survival", options: ["survival", "creative", "adventure", "spectator"] },
    toggle("hardcore", false),
    toggle("pvp", true, { gamerule: "pvp" }),
    toggle("force-gamemode", false),
    toggle("allow-flight", false),
    toggle("enable-command-block", false, { gamerule: "command_blocks_work" }),
    number("spawn-protection", 16, 0, INT_MAX),
    number("player-idle-timeout", 0, 0, INT_MAX),
  ],
  world: [
    text("level-seed", "seed"),
    text("level-name", "text", "world"),
    {
      key: "level-type",
      kind: "select",
      fallback: "minecraft:normal",
      options: ["minecraft:normal", "minecraft:flat", "minecraft:large_biomes", "minecraft:amplified"],
      legacy: ["default", "flat", "largeBiomes", "amplified"],
    },
    toggle("generate-structures", true),
    toggle("allow-nether", true, { gamerule: "allow_entering_nether_using_portals" }),
    toggle("spawn-animals", true, { gamerule: "spawn_mobs" }),
    toggle("spawn-monsters", true, { gamerule: "spawn_monsters" }),
    toggle("spawn-npcs", true, { gamerule: "spawn_mobs" }),
    number("max-world-size", 29999984, 1, 29999984),
  ],
  distance: [
    number("view-distance", 10, 3, 32),
    number("simulation-distance", 10, 3, 32, newer),
    number("entity-broadcast-range-percentage", 100, 10, 1000, newer),
    number("pause-when-empty-seconds", 60, -1, INT_MAX, newer),
  ],
  access: [
    toggle("online-mode", true),
    toggle("white-list", false),
    toggle("enforce-whitelist", false),
    toggle("enforce-secure-profile", true, newer),
    toggle("prevent-proxy-connections", false),
  ],
  network: [
    number("server-port", 25565, 1, 65535),
    number("network-compression-threshold", 256, -1, INT_MAX),
    toggle("enable-query", false),
    number("query.port", 25565, 1, 65535),
    toggle("enable-rcon", false),
    number("rcon.port", 25575, 1, 65535),
    text("rcon.password", "secret"),
    text("resource-pack"),
    text("resource-pack-sha1"),
    toggle("require-resource-pack", false, newer),
  ],
};

/** The typed field of each key. */
export const FIELDS: ReadonlyMap<string, FieldDef> = new Map(
  (Object.entries(TYPED) as [SectionId, Entry[]][]).flatMap(([section, entries]) => entries.map((entry) => [entry.key, { ...entry, section }] as const)),
);

/** The section a key is edited in. */
export const sectionOf = (key: string): SectionId => FIELDS.get(key)?.section ?? "other";

/** Keys whose values are masked: passwords, secrets and tokens. */
export const isSecret = (key: string) => /(password|secret|token)$/i.test(key);

/** The message id of a typed key: `query.port` → `queryPort`; the catalogues have one for every key in `FIELDS`. */
export const messageId = (key: string) => key.replace(/[.-](\w)/g, (_, char: string) => char.toUpperCase()) as FieldId;

/** The message id of a choice: `minecraft:large_biomes` and the older `largeBiomes` read the same. */
export const optionId = (option: string) => {
  const plain = option.replace("minecraft:", "").replace(/_(\w)/g, (_, char: string) => char.toUpperCase());
  return (plain === "default" || option === "minecraft:normal" ? "normalWorld" : plain) as OptionId;
};

/** Old files hold these as numbers. */
export const NUMBERED: Record<string, readonly string[]> = {
  difficulty: ["peaceful", "easy", "normal", "hard"],
  gamemode: ["survival", "creative", "adventure", "spectator"],
};
