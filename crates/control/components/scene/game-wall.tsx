import { useEffect, useRef } from "react";

import { PRESETS, presetCover } from "@/components/games/presets";
import { motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

import { layCanvas } from "./canvas";
import { WallGl } from "./wall-gl";

const steam = (app: number) => `/art/steam/${app}/cover`;

/** Games of every kind the panel runs. Minecraft, which has no store page, brings two of its scenes. */
const COVERS = [
  steam(892970), // Valheim
  presetCover("forest"),
  steam(526870), // Satisfactory
  steam(252490), // Rust
  steam(105600), // Terraria
  steam(1623730), // Palworld
  steam(108600), // Project Zomboid
  steam(730), // Counter-Strike 2
  presetCover("nether"),
  steam(427520), // Factorio
  steam(1203620), // Enshrouded
  steam(1604030), // V Rising
];

const load = (src: string) =>
  new Promise<HTMLImageElement | null>((done) => {
    const picture = new Image();
    picture.onload = () => done(picture);
    picture.onerror = () => done(null);
    picture.src = src;
  });

/**
 * A curved wall of game covers that turns around the viewer: games sleep at its sides and wake up in the middle. A
 * decoration; the parent gives it its size. Without WebGL 2 its place stays empty.
 */
export function GameWall({ className }: { className?: string }) {
  const host = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!host.current) return;
    const canvas = layCanvas(host.current, "cursor-grab touch-pan-y active:cursor-grabbing");
    let wall: WallGl | null = null;
    let gone = false;
    try {
      wall = new WallGl(canvas, !motionAllowed());
    } catch {
      canvas.remove();
      return;
    }
    void Promise.all(COVERS.map(load)).then(async (covers) => {
      let pictures = covers.filter((cover) => cover !== null);
      // An instance that does not fetch store art, or cannot reach it, shows the scenes that ship with it.
      if (pictures.length < 6) pictures = (await Promise.all(PRESETS.map((id) => load(presetCover(id))))).filter((cover) => cover !== null);
      if (!gone) wall?.show(pictures);
    });
    return () => {
      gone = true;
      wall?.dispose();
      canvas.remove();
    };
  }, []);

  return (
    <div ref={host} aria-hidden className={cn("relative [mask-image:linear-gradient(90deg,transparent,black_14%,black_86%,transparent)]", className)} />
  );
}
