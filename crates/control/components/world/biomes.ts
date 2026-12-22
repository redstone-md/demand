import type { Preset } from "@/components/games/presets";

export type Rgb = [number, number, number];
export type Plant = "oak" | "spruce" | "cactus" | "mushroom" | "crystal";

/** The colours and plants of an island, as sRGB. */
export interface Biome {
  top: Rgb;
  under: Rgb;
  rock: Rgb;
  /** Bands through the rock, as in a mesa. */
  bands?: Rgb[];
  leaves: Rgb;
  trunk: Rgb;
  water: Rgb;
  /** Lava and the like shine by themselves. */
  waterGlow?: boolean;
  pond: number;
  plant: Plant;
  plants: number;
  wall: Rgb;
  roof: Rgb;
  lamp: Rgb;
}

const hex = (value: string): Rgb => {
  const number = Number.parseInt(value.slice(1), 16);
  return [((number >> 16) & 255) / 255, ((number >> 8) & 255) / 255, (number & 255) / 255];
};

const LAMP = hex("#ffb347");
const base = {
  under: hex("#7c5337"),
  rock: hex("#70747d"),
  trunk: hex("#5f4129"),
  water: hex("#3d93db"),
  wall: hex("#d9c39a"),
  roof: hex("#8d4b36"),
  lamp: LAMP,
  pond: 2.3,
  plant: "oak" as Plant,
  plants: 5,
};

export const BIOMES: Record<Preset, Biome> = {
  forest: { ...base, top: hex("#74b84c"), leaves: hex("#3f8f3c") },
  ocean: { ...base, top: hex("#ead9a2"), under: hex("#d3bb7d"), rock: hex("#5f9c94"), leaves: hex("#58b06a"), water: hex("#2fb4d8"), roof: hex("#2f7f8f"), pond: 3.6, plants: 3 },
  snow: { ...base, top: hex("#eef4fa"), leaves: hex("#3f6f5b"), rock: hex("#7f8ea3"), water: hex("#9fd3f2"), wall: hex("#8a6a4c"), roof: hex("#eef4fa"), plant: "spruce", plants: 7 },
  desert: { ...base, top: hex("#ecd394"), under: hex("#d9b871"), rock: hex("#c59a58"), leaves: hex("#5c9a48"), wall: hex("#efe0b4"), roof: hex("#c77f43"), pond: 1.7, plant: "cactus", plants: 6 },
  mesa: { ...base, top: hex("#d9773b"), under: hex("#c1592f"), rock: hex("#a8482b"), bands: [hex("#e0a25e"), hex("#b4502d"), hex("#f0dcb8"), hex("#8f3d28")], leaves: hex("#7f9a45"), wall: hex("#e8c08a"), roof: hex("#7a3324"), pond: 1.8, plant: "cactus", plants: 5 },
  cherry: { ...base, top: hex("#8cc864"), leaves: hex("#f5a6c8"), trunk: hex("#4a2f35"), wall: hex("#f3d9dc"), roof: hex("#b3567a"), plants: 6 },
  dusk: { ...base, top: hex("#4f8a4a"), leaves: hex("#2f6a48"), rock: hex("#565b6b"), wall: hex("#b08a63"), roof: hex("#4c3b5e"), plant: "spruce", plants: 7 },
  swamp: { ...base, top: hex("#6c8a45"), leaves: hex("#4c6f38"), water: hex("#5b8a63"), rock: hex("#5e665c"), roof: hex("#5a4a33"), pond: 3.2, plants: 5 },
  nether: { ...base, top: hex("#a23436"), under: hex("#7c2529"), rock: hex("#4d2a30"), leaves: hex("#e0523a"), trunk: hex("#e9d8b8"), water: hex("#ff7a1f"), waterGlow: true, wall: hex("#4a1e25"), roof: hex("#2c1218"), lamp: hex("#ff9a4a"), pond: 2.8, plant: "mushroom", plants: 5 },
  end: { ...base, top: hex("#e6e3a8"), under: hex("#cfca8c"), rock: hex("#a9a472"), leaves: hex("#b98be8"), trunk: hex("#8a63b5"), water: hex("#6a3fa8"), waterGlow: true, wall: hex("#9a6fc0"), roof: hex("#5e3a86"), lamp: hex("#d9a8ff"), pond: 1.6, plant: "crystal", plants: 6 },
};

