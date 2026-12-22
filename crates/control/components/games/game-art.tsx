import type { ArtView } from "@volt/api";
import { Axe, Crosshair, Factory, Gamepad2, Headphones, Pickaxe, Rocket, Sword, type LucideIcon } from "lucide-react";
import { useState, type CSSProperties, type ReactNode } from "react";

import { isPreset, presetBanner, presetCover, presetFor, presetIcon } from "@/components/games/presets";
import { LiveBanner } from "@/components/world/live-banner";
import type { WorldState } from "@/components/world/types";
import { cn } from "@/lib/utils";

// Without artwork a game is drawn from its name: an icon by genre and a hue that stays the same.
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

/** What artwork a game or server has; the panel's `art` field, or nothing for a drawn tile. */
export interface GameArtSource {
  /** The game's name, which picks the scene or the drawn icon. */
  name: string;
  /** The egg id, which picks the drawn colour. */
  seed: string;
  art?: ArtView | null;
}

type Slot = "banner" | "cover" | "icon";

const preset = { banner: presetBanner, cover: presetCover, icon: presetIcon };

/** The picture for a slot: an own image, then a chosen scene, then the store's art, then the software's scene. */
export function artUrl({ name, art }: GameArtSource, slot: Slot): string | null {
  const chosen = slot === "icon" ? art?.iconPreset : art?.bannerPreset;
  const custom = slot === "icon" ? art?.customIcon : art?.customBanner;
  const own = slot === "icon" ? art?.iconUrl : slot === "banner" ? art?.bannerUrl : custom ? art?.bannerUrl : art?.coverUrl;
  if (custom && own) return own;
  if (isPreset(chosen)) return preset[slot](chosen);
  if (own) return own;
  const scene = presetFor(name);
  return scene ? preset[slot](scene) : null;
}

/** A picture that leaves the drawn tile under it in place when it cannot load, such as a panel without internet. */
function Picture({ src, className }: { src: string; className?: string }) {
  const [failed, setFailed] = useState<string | null>(null);
  if (failed === src) return null;
  return (
    <img
      key={src}
      src={src}
      alt=""
      loading="lazy"
      decoding="async"
      onError={() => setFailed(src)}
      className={cn("absolute inset-0 size-full object-cover", className)}
    />
  );
}

/** A game's square icon tile. */
export function GameIcon({ className, ...source }: GameArtSource & { className?: string }) {
  const Icon = gameIcon(source.name);
  const src = artUrl(source, "icon");
  // The block icons stand on a plain tile; a store icon or an own picture fills it.
  const block = src?.startsWith("/presets/") ?? false;
  return (
    <span
      aria-hidden="true"
      style={block ? undefined : tint(gameHue(source.seed))}
      className={cn("relative grid size-10 shrink-0 place-items-center overflow-hidden rounded-xl text-white shadow-sm", block && "bg-muted", className)}
    >
      {!block && <Icon className="size-[45%]" />}
      {src && <Picture src={src} className={block ? "object-contain p-[9%]" : undefined} />}
    </span>
  );
}

interface GamePanelProps extends GameArtSource {
  /** `cover` is upright, for a shelf of games; `banner` is wide. */
  slot?: "banner" | "cover";
  className?: string;
  /** For the picture itself, such as a zoom on hover. */
  imageClassName?: string;
  /** Brings the picture to life in the look of a server's state. */
  live?: WorldState;
  children?: ReactNode;
}

/** A wide banner or an upright cover: the game's artwork over a tile in its colours, with the content on top. */
export function GameBanner({ slot = "banner", className, imageClassName, live, children, ...source }: GamePanelProps) {
  const Icon = gameIcon(source.name);
  const src = artUrl(source, slot);
  return (
    <div style={tint(gameHue(source.seed))} className={cn("relative isolate overflow-clip", className)}>
      <Icon aria-hidden="true" className="absolute -right-6 -bottom-10 -z-10 size-48 rotate-[-12deg] text-white/15" />
      {src && live ? (
        <LiveBanner src={src} state={live} className="absolute inset-0 -z-10" imageClassName={imageClassName} />
      ) : (
        src && <Picture src={src} className={cn("-z-10", imageClassName)} />
      )}
      {children}
    </div>
  );
}
