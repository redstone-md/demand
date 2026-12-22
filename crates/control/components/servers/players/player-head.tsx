import { createContext, useContext, useRef, type CSSProperties } from "react";

import { useGaze } from "@/components/servers/players/use-gaze";
import { cn } from "@/lib/utils";

/** Whether names on these pages are Minecraft players, who have a skin; set by the server's frame. */
export const MinecraftPlayers = createContext(false);

interface PlayerHeadProps {
  name: string;
  /** The player's id, when known; it finds the skin of a renamed player. */
  id?: string | null;
  /** Edge in pixels; a multiple of 8 keeps the pixels of a skin square. */
  size?: 16 | 24 | 32 | 40 | 48;
  /** `hover` turns the head towards the pointer over the nearest `data-gaze` element, `always` is a cube from the start. */
  look?: "flat" | "hover" | "always";
  className?: string;
}

/** The sides of a head: its place in the picture, the turn that puts it on the cube and the light it gets. */
const SIDES = [
  { col: 1, row: 1, turn: "rotateY(0deg)", light: 1 },
  { col: 0, row: 1, turn: "rotateY(-90deg)", light: 0.72 },
  { col: 2, row: 1, turn: "rotateY(90deg)", light: 0.72 },
  { col: 3, row: 1, turn: "rotateY(180deg)", light: 0.6 },
  { col: 1, row: 0, turn: "rotateX(90deg)", light: 1.08 },
  { col: 2, row: 0, turn: "rotateX(-90deg)", light: 0.5 },
];
/** The hat's sides start four further on. */
const HAT = 4;

/** These two play upside down, as they do in the game. */
const TURNED = new Set(["dinnerbone", "grumm"]);

const vars = (values: Record<`--${string}`, string | number>) => values as CSSProperties;
const place = (col: number, row: number) => ({ "--col": col, "--row": row });

/**
 * A player: the head from their Minecraft skin, or a letter for other games. The panel serves the picture itself,
 * a drawn head for players without a skin. The name always stands beside it, so it is decoration.
 */
export function PlayerHead({ name, id, size = 16, look = "flat", className }: PlayerHeadProps) {
  const minecraft = useContext(MinecraftPlayers);
  const root = useRef<HTMLSpanElement>(null);
  const awake = useGaze(root, minecraft && look === "hover", minecraft && look !== "flat");
  if (!minecraft) return <Initial name={name} size={size} className={className} />;
  const skin = `url("/heads/${encodeURIComponent(name)}${id ? `?id=${encodeURIComponent(id)}` : ""}")`;
  const cube = look === "always" || awake;
  return (
    <span
      ref={root}
      aria-hidden="true"
      style={vars({ "--head": `${size}px`, "--skin": skin })}
      className={cn("head", cube && "head-stage", TURNED.has(name.toLowerCase()) && "head-turned", className)}
    >
      {cube ? (
        <span className="head-cube">
          {[0, HAT].map((from) => (
            <span key={from} className={from ? "head-hat" : "head-base"}>
              {SIDES.map(({ col, row, turn, light }) => (
                <span key={turn} className="head-side head-shade" style={vars({ ...place(from + col, row), "--turn": turn, "--light": light })} />
              ))}
            </span>
          ))}
        </span>
      ) : (
        <>
          <span className="head-side" style={vars(place(1, 1))} />
          <span className="head-side" style={vars(place(HAT + 1, 1))} />
        </>
      )}
    </span>
  );
}

/** A player of a game without skins: the first letter over two colours taken from the name. */
function Initial({ name, size, className }: { name: string; size: number; className?: string }) {
  let hash = 0;
  for (const char of name) hash = (hash * 31 + (char.codePointAt(0) ?? 0)) % 360;
  const letter = [...name.replace(/^[^\p{L}\p{N}]+/u, "")][0] ?? "?";
  return (
    <span
      aria-hidden="true"
      style={{
        width: size,
        height: size,
        fontSize: size * 0.48,
        backgroundImage: `radial-gradient(circle at 28% 18%, hsl(${hash} 70% 62%), hsl(${(hash + 38) % 360} 58% 40%) 55%, hsl(${(hash + 70) % 360} 55% 26%))`,
      }}
      className={cn("inline-flex shrink-0 items-center justify-center rounded-full font-sans leading-none font-bold text-white uppercase ring-1 ring-white/15 ring-inset", className)}
    >
      {letter}
    </span>
  );
}
