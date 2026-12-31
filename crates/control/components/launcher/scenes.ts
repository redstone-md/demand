import type { Backdrop, Scene } from "@volt/api";

/** The landscapes players have in the launcher, drawn for Relic. */
export const SCENES = ["mine", "deep", "forest", "desert", "snow"] as const satisfies readonly Scene[];

export const sceneWide = (scene: Scene) => `/launcher/${scene}.webp`;
export const sceneIsle = (scene: Scene) => `/launcher/${scene}-isle.webp`;

/** What the Island look paints behind an island, from top to bottom. */
export const AIR: Record<Scene, [string, string]> = {
  mine: ["#3b2517", "#b9803c"],
  deep: ["#15123f", "#4c43a8"],
  forest: ["#14506a", "#63a68c"],
  desert: ["#7d2f2a", "#e39a5c"],
  snow: ["#24347c", "#8ea9e4"],
};

/** The picture on a server's card. */
export const cardOf = ({ bannerUrl, scene }: Backdrop) => bannerUrl ?? sceneWide(scene);
