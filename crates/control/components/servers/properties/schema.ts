import {
  Cable,
  Gauge,
  Globe2,
  Info,
  Mountain,
  PawPrint,
  ShieldCheck,
  Swords,
  Trophy,
  Users,
  type LucideIcon,
} from "lucide-react";

import type { Messages } from "@/lib/i18n/messages";

type PropertyMessages = Messages["properties"];
/** Message ids of fields, groups and select options. */
export type FieldId = keyof PropertyMessages["fields"];
export type GroupId = keyof PropertyMessages["groups"];
export type OptionId = keyof PropertyMessages["options"];
export type ColorId = keyof PropertyMessages["motd"]["colors"];

/** How a key is edited. `secret` is a masked text field. */
export type FieldKind = "switch" | "number" | "select" | "text" | "motd" | "seed" | "secret";

export interface FieldDef {
  key: string;
  kind: FieldKind;
  /** The vanilla default, shown while the file lacks the key. */
  fallback: string;
  min?: number;
  max?: number;
  options?: readonly string[];
  /** Older spellings of `options`, shown instead when the file holds one of them. */
  legacy?: readonly string[];
  /** Spans the whole row. */
  wide?: boolean;
  /** Newer versions moved the key to this game rule; absent from a written file means it moved. */
  gamerule?: string;
}

export interface GroupDef {
  id: GroupId;
  icon: LucideIcon;
  /** Token colour of the icon and the card's top rule. */
  accent: "chart-1" | "chart-2" | "chart-3" | "chart-4" | "chart-5";
  fields: FieldDef[];
}

export type TabId = "information" | "gameplay" | "world" | "network" | "other";

export const TAB_IDS: readonly TabId[] = ["information", "gameplay", "world", "network", "other"];

const INT_MAX = 2147483647;
const on = (key: string, gamerule?: string): FieldDef => ({ key, kind: "switch", fallback: "true", gamerule });
const off = (key: string): FieldDef => ({ key, kind: "switch", fallback: "false" });
const number = (key: string, fallback: number, min: number, max: number): FieldDef => ({
  key,
  kind: "number",
  fallback: String(fallback),
  min,
  max,
});

/** Typed groups per sub-tab; every key not listed here is in the Other table. Defaults are vanilla 1.20-1.21. */
export const GROUPS: Record<Exclude<TabId, "other">, GroupDef[]> = {
  information: [
    {
      id: "info",
      icon: Info,
      accent: "chart-1",
      fields: [{ key: "motd", kind: "motd", fallback: "A Minecraft Server", wide: true }, number("max-players", 20, 0, INT_MAX)],
    },
    { id: "security", icon: ShieldCheck, accent: "chart-2", fields: [on("online-mode"), off("white-list"), off("enforce-whitelist")] },
  ],
  gameplay: [
    {
      id: "rules",
      icon: Trophy,
      accent: "chart-3",
      fields: [
        { key: "difficulty", kind: "select", fallback: "easy", options: ["peaceful", "easy", "normal", "hard"] },
        { key: "gamemode", kind: "select", fallback: "survival", options: ["survival", "creative", "adventure", "spectator"] },
        off("force-gamemode"),
      ],
    },
    { id: "interactions", icon: Swords, accent: "chart-4", fields: [on("pvp", "pvp"), off("allow-flight")] },
    { id: "worldRules", icon: Users, accent: "chart-5", fields: [off("hardcore"), number("spawn-protection", 16, 0, INT_MAX)] },
  ],
  world: [
    {
      id: "generation",
      icon: Mountain,
      accent: "chart-1",
      fields: [
        { key: "level-seed", kind: "seed", fallback: "", wide: true },
        { key: "level-name", kind: "text", fallback: "world" },
        {
          key: "level-type",
          kind: "select",
          fallback: "minecraft:normal",
          options: ["minecraft:normal", "minecraft:flat", "minecraft:large_biomes", "minecraft:amplified"],
          legacy: ["default", "flat", "largeBiomes", "amplified"],
        },
        number("max-world-size", 29999984, 1, 29999984),
        on("generate-structures"),
      ],
    },
    { id: "performance", icon: Gauge, accent: "chart-2", fields: [number("view-distance", 10, 3, 32), number("simulation-distance", 10, 3, 32)] },
    { id: "dimensions", icon: Globe2, accent: "chart-3", fields: [on("allow-nether", "allow_entering_nether_using_portals")] },
    {
      id: "spawning",
      icon: PawPrint,
      accent: "chart-4",
      fields: [on("spawn-animals", "spawn_mobs"), on("spawn-monsters", "spawn_monsters"), on("spawn-npcs", "spawn_mobs")],
    },
  ],
  network: [
    {
      id: "connection",
      icon: Cable,
      accent: "chart-5",
      fields: [
        number("server-port", 25565, 1, 65535),
        number("query.port", 25565, 1, 65535),
        off("enable-query"),
        on("enable-status"),
        off("enable-rcon"),
        number("rcon.port", 25575, 1, 65535),
        { key: "rcon.password", kind: "secret", fallback: "" },
        number("network-compression-threshold", 256, -1, INT_MAX),
        off("prevent-proxy-connections"),
        off("hide-online-players"),
      ],
    },
  ],
};

/** The typed field of each key, with its sub-tab. */
export const FIELDS: ReadonlyMap<string, { field: FieldDef; tab: TabId }> = new Map(
  (Object.entries(GROUPS) as [Exclude<TabId, "other">, GroupDef[]][]).flatMap(([tab, groups]) =>
    groups.flatMap((group) => group.fields.map((field) => [field.key, { field, tab }] as const)),
  ),
);

/** The sub-tab a key is edited on. */
export const tabOf = (key: string): TabId => FIELDS.get(key)?.tab ?? "other";

/** Keys whose values are masked: passwords, secrets and tokens. */
export const isSecret = (key: string) => /(password|secret|token)$/i.test(key);

/** The message id of a typed key: `query.port` → `queryPort`; the catalogues have one for every key in `GROUPS`. */
export const messageId = (key: string) => key.replace(/[.-](\w)/g, (_, char: string) => char.toUpperCase()) as FieldId;

/** Old files hold the difficulty as a number. */
export const LEGACY_DIFFICULTY: Record<string, string> = { "0": "peaceful", "1": "easy", "2": "normal", "3": "hard" };
