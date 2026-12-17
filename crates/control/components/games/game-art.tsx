import {
  Axe,
  Crosshair,
  Factory,
  Gamepad2,
  Headphones,
  Pickaxe,
  Rocket,
  Sword,
  type LucideIcon,
} from "lucide-react";
import type { CSSProperties, ReactNode } from "react";

import { cn } from "@/lib/utils";

// Eggs carry no artwork, so a game is drawn from its name: an icon by genre and a hue that stays the same.
const ICONS: [RegExp, LucideIcon][] = [
  [/minecraft|paper|spigot|bukkit|forge|fabric|purpur|velocity|bungee|waterfall|nukkit|bedrock/i, Pickaxe],
  [/teamspeak|ts3|mumble|voice|discord/i, Headphones],
  [/rust|valheim|ark|dayz|conan|7 days|palworld|enshrouded|v rising/i, Axe],
  [/terraria|starbound|mordhau|chivalry/i, Sword],
  [/counter|cs2|csgo|source|garry|tf2|insurgency|squad|arma/i, Crosshair],
  [/factorio|satisfactory|openttd/i, Factory],
  [/space|empyrion|stationeers|eco/i, Rocket],
];

/** The icon for a game, guessed from its name. */
export function gameIcon(name: string): LucideIcon {
  return ICONS.find(([pattern]) => pattern.test(name))?.[1] ?? Gamepad2;
}

/** A stable hue, 0–359, for a game's id. */
export function gameHue(seed: string): number {
  let hash = 0;
  for (const char of seed) hash = (hash * 31 + char.charCodeAt(0)) | 0;
  return Math.abs(hash) % 360;
}

const tint = (hue: number): CSSProperties => ({
  background: `linear-gradient(135deg, oklch(0.55 0.14 ${hue}), oklch(0.32 0.09 ${(hue + 50) % 360}))`,
});

interface GameArtProps {
  /** The game's name, which picks the icon. */
  name: string;
  /** The egg id, which picks the colour. */
  seed: string;
  className?: string;
}

/** A game's square icon tile. */
export function GameIcon({ name, seed, className }: GameArtProps) {
  const Icon = gameIcon(name);
  return (
    <span
      aria-hidden="true"
      style={tint(gameHue(seed))}
      className={cn("relative grid size-10 shrink-0 place-items-center rounded-xl text-white shadow-sm", className)}
    >
      <Icon className="size-[45%]" />
    </span>
  );
}

/** A wide banner in the game's colours, with a dotted texture and the icon large at the right. */
export function GameBanner({ name, seed, className, children }: GameArtProps & { children?: ReactNode }) {
  const Icon = gameIcon(name);
  return (
    <div style={tint(gameHue(seed))} className={cn("relative isolate overflow-hidden", className)}>
      <div
        aria-hidden="true"
        className="absolute inset-0 -z-10 opacity-25 [background-image:radial-gradient(white_1px,transparent_1px)] [background-size:14px_14px] [mask-image:linear-gradient(to_left,black,transparent_75%)]"
      />
      <Icon aria-hidden="true" className="absolute -right-6 -bottom-10 -z-10 size-48 rotate-[-12deg] text-white/15" />
      {children}
    </div>
  );
}
