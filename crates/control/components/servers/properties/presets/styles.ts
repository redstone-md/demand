import { Flame, Globe, Hammer, Users, type LucideIcon } from "lucide-react";

import type { Messages } from "@/lib/i18n/messages";

import { baseline, isAbsent, setValue, valueOf, named, type DiffLine, type Draft, type Saved } from "../draft";
import { FIELDS, sectionOf } from "../schema";

type StyleId = Extract<keyof Messages["properties"]["presets"], "friends" | "public" | "hardcore" | "creative">;

export interface ServerStyle {
  id: StyleId;
  icon: LucideIcon;
  values: Record<string, string>;
}

/** Only what makes the style: everything else stays as the owner has it. */
export const STYLES: readonly ServerStyle[] = [
  {
    id: "friends",
    icon: Users,
    values: { "white-list": "true", "enforce-whitelist": "true", "max-players": "10", difficulty: "normal", gamemode: "survival", "spawn-protection": "0" },
  },
  {
    id: "public",
    icon: Globe,
    values: {
      "white-list": "false",
      "online-mode": "true",
      "max-players": "50",
      difficulty: "normal",
      "spawn-protection": "16",
      "player-idle-timeout": "15",
      "view-distance": "8",
      "simulation-distance": "6",
    },
  },
  { id: "hardcore", icon: Flame, values: { hardcore: "true", difficulty: "hard", gamemode: "survival", "force-gamemode": "false" } },
  {
    id: "creative",
    icon: Hammer,
    values: {
      gamemode: "creative",
      "force-gamemode": "true",
      hardcore: "false",
      difficulty: "peaceful",
      "allow-flight": "true",
      "enable-command-block": "true",
      "spawn-protection": "0",
    },
  },
];

/** What a style would change now, and the keys it cannot set in this server's version. */
export function plan({ values }: ServerStyle, draft: Draft, saved: Saved, managed: ReadonlySet<string>) {
  const lines: DiffLine[] = [];
  const skipped: string[] = [];
  let next = draft;
  for (const [key, after] of Object.entries(values)) {
    const field = FIELDS.get(key);
    if (!field || managed.has(key)) continue;
    if (isAbsent(field, saved)) {
      skipped.push(key);
      continue;
    }
    const before = valueOf(draft, saved, key) ?? baseline(saved, key) ?? "";
    if (named(key, before) === after) continue;
    lines.push({ section: sectionOf(key), key, kind: "changed", before, after });
    next = setValue(next, saved, key, after);
  }
  return { lines, skipped, next };
}
