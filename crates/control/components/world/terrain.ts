import type { Biome, Rgb } from "./biomes";

/** How the shader treats a cube. */
export const Kind = { Solid: 0, Water: 1, Glow: 2, Leaves: 3 } as const;

export interface Voxel {
  x: number;
  y: number;
  z: number;
  color: Rgb;
  kind: number;
}

export interface Land {
  voxels: Map<string, Voxel>;
  /** Where light spills from, in cubes. */
  lamps: [number, number, number][];
  chimney: [number, number, number];
}

const RADIUS = 7.4;
const HOUSE = { x: -4, z: -3, width: 4, depth: 3 };

export const key = (x: number, y: number, z: number) => `${x},${y},${z}`;

/** A repeatable stream of numbers in 0–1 from a text (mulberry32 over an FNV hash). */
export function randomFrom(seed: string): () => number {
  let state = 2166136261;
  for (const char of seed) state = Math.imul(state ^ char.charCodeAt(0), 16777619);
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Smooth value noise on a grid of its own. */
function noiseFrom(random: () => number) {
  const grid = Array.from({ length: 256 }, random);
  const at = (x: number, z: number) => grid[(((x & 15) << 4) | (z & 15)) & 255];
  const ease = (t: number) => t * t * (3 - 2 * t);
  return (x: number, z: number) => {
    const [ix, iz] = [Math.floor(x), Math.floor(z)];
    const [fx, fz] = [ease(x - ix), ease(z - iz)];
    const near = at(ix, iz) * (1 - fx) + at(ix + 1, iz) * fx;
    const far = at(ix, iz + 1) * (1 - fx) + at(ix + 1, iz + 1) * fx;
    return near * (1 - fz) + far * fz;
  };
}

/** Builds the land of one island: ground on a tapering rock, a pond that spills over, a house, lamps and plants. */
export function buildLand(biome: Biome, seed: string): Land {
  const random = randomFrom(seed);
  const noise = noiseFrom(random);
  const voxels = new Map<string, Voxel>();
  const lamps: Land["lamps"] = [];
  const put = (x: number, y: number, z: number, color: Rgb, kind: number = Kind.Solid) => voxels.set(key(x, y, z), { x, y, z, color, kind });
  const heights = new Map<string, number>();
  const taken = new Set<string>();
  const column = (x: number, z: number) => `${x},${z}`;
  const inHouse = (x: number, z: number, margin = 0) =>
    x >= HOUSE.x - margin && x < HOUSE.x + HOUSE.width + margin && z >= HOUSE.z - margin && z < HOUSE.z + HOUSE.depth + margin;

  const pond = { x: 2.6, z: 2.4 };
  const isWater = (x: number, z: number) => {
    const lake = Math.hypot(x - pond.x, z - pond.z) + noise(x * 0.7, z * 0.7) * 1.2 < biome.pond + 0.4;
    // A stream leaves the pond towards the viewer and falls off the edge.
    const stream = z >= pond.z && Math.abs(x - pond.x + 0.4) < 0.9;
    return (lake || stream) && !inHouse(x, z, 1);
  };

  for (let x = -8; x <= 8; x++) {
    for (let z = -8; z <= 8; z++) {
      const reach = Math.hypot(x, z) + (noise(x * 0.45 + 9, z * 0.45 + 3) - 0.5) * 3.4;
      if (reach > RADIUS) continue;
      const inner = 1 - Math.max(0, reach) / RADIUS;
      const wet = isWater(x, z);
      const hill = z < 0 || x < 0 ? noise(x * 0.36, z * 0.36) * 4.2 * inner : noise(x * 0.4, z * 0.4) * 1.6 * inner;
      const height = wet || inHouse(x, z, 1) ? 0 : Math.max(0, Math.round(hill - 0.35));
      const depth = Math.round(Math.pow(inner, 0.72) * 8 + noise(x * 0.9, z * 0.9) * 2.2) + 1;
      heights.set(column(x, z), height);
      if (wet) {
        put(x, 0, z, biome.water, Kind.Water);
        taken.add(column(x, z));
      } else put(x, height, z, biome.top);
      for (let y = wet ? -1 : height - 1; y >= -depth; y--) {
        const soil = y > height - 3 && y > -2;
        const band = biome.bands?.[Math.abs(y + 20) % biome.bands.length];
        put(x, y, z, soil && !band ? biome.under : (band ?? biome.rock));
      }
    }
  }
  spill(voxels, heights, put, biome);
  const chimney = house(put, biome, lamps, HOUSE.x, HOUSE.z);
  for (let x = HOUSE.x - 1; x <= HOUSE.x + HOUSE.width; x++) for (let z = HOUSE.z - 1; z <= HOUSE.z + HOUSE.depth; z++) taken.add(column(x, z));

  const spots = [...heights.keys()]
    .filter((spot) => !taken.has(spot))
    .map((spot) => spot.split(",").map(Number) as [number, number])
    .filter(([x, z]) => Math.hypot(x, z) < RADIUS - 1.2)
    .map((spot) => ({ spot, order: random() }))
    .sort((a, b) => a.order - b.order)
    .map(({ spot }) => spot);
  const chosen: [number, number][] = [];
  for (const [x, z] of spots) {
    if (chosen.length >= biome.plants) break;
    if (chosen.some(([ox, oz]) => Math.hypot(x - ox, z - oz) < 3.1)) continue;
    // Tall plants in front would hide the house.
    if (x > -4 && z > 0 && x + z < 5 && x < 2) continue;
    chosen.push([x, z]);
    plant(put, biome, x, (heights.get(column(x, z)) ?? 0) + 1, z, random);
  }
  // Two lamps on the ground that is left, nearest to the door.
  const free = spots.filter(([x, z]) => chosen.every(([ox, oz]) => Math.hypot(x - ox, z - oz) > 1.6));
  free.sort((a, b) => Math.hypot(a[0] + 1, a[1] - 2) - Math.hypot(b[0] + 1, b[1] - 2));
  for (const [x, z] of [free[0], free.find(([fx, fz]) => Math.hypot(fx - (free[0]?.[0] ?? 0), fz - (free[0]?.[1] ?? 0)) > 4)].filter((spot) => !!spot)) {
    const y = (heights.get(column(x, z)) ?? 0) + 1;
    put(x, y, z, biome.trunk);
    put(x, y + 1, z, biome.lamp, Kind.Glow);
    lamps.push([x, y + 1, z]);
  }
  return { voxels, lamps, chimney };
}

type Put = (x: number, y: number, z: number, color: Rgb, kind?: number) => unknown;

/** Water that reaches the front edge falls in a thinning column. */
function spill(voxels: Map<string, Voxel>, heights: Map<string, number>, put: Put, biome: Biome) {
  const edge = [...voxels.values()].filter(({ x, y, z, kind }) => kind === Kind.Water && y === 0 && !heights.has(`${x},${z + 1}`));
  for (const { x, z } of edge) {
    const length = 6 + ((x * 7 + 21) % 4);
    for (let y = 0; y > -length; y--) put(x, y, z + 1, biome.water, Kind.Water);
  }
}

function house(put: Put, biome: Biome, lamps: Land["lamps"], x0: number, z0: number): [number, number, number] {
  const { width, depth } = HOUSE;
  for (let x = 0; x < width; x++) {
    for (let z = 0; z < depth; z++) {
      for (let y = 1; y <= 3; y++) {
        const corner = (x === 0 || x === width - 1) && (z === 0 || z === depth - 1);
        const window = y === 2 && ((z === depth - 1 && x === 2) || (x === width - 1 && z === 1));
        const door = z === depth - 1 && x === 1 && y < 3;
        put(x0 + x, y, z0 + z, window ? biome.lamp : corner || door ? biome.trunk : biome.wall, window ? Kind.Glow : Kind.Solid);
        if (window) lamps.push([x0 + x, y, z0 + z]);
      }
    }
  }
  // A stepped roof, wider than the walls.
  for (let step = 0; step < 3; step++) {
    for (let x = -1; x <= width; x++) for (let z = -1 + step; z <= depth - step; z++) put(x0 + x, 4 + step, z0 + z, biome.roof);
  }
  for (let y = 5; y <= 7; y++) put(x0 + width - 1, y, z0, biome.rock);
  return [x0 + width - 1, 8, z0];
}

function plant(put: Put, biome: Biome, x: number, y: number, z: number, random: () => number) {
  const { leaves, trunk } = biome;
  const tall = 2 + Math.floor(random() * 2);
  if (biome.plant === "cactus") {
    for (let i = 0; i <= tall; i++) put(x, y + i, z, leaves);
    if (random() > 0.4) {
      put(x + 1, y + 1, z, leaves);
      put(x + 1, y + 2, z, leaves);
    }
    return;
  }
  if (biome.plant === "crystal" || biome.plant === "pylon") {
    const height = tall + 1;
    for (let i = 0; i < height; i++) put(x, y + i, z, biome.plant === "pylon" ? trunk : leaves);
    put(x, y + height, z, biome.plant === "pylon" ? biome.lamp : leaves, Kind.Glow);
    if (biome.plant === "crystal") put(x + 1, y, z, leaves, Kind.Glow);
    return;
  }
  for (let i = 0; i < tall; i++) put(x, y + i, z, trunk);
  if (biome.plant === "mushroom") {
    for (let dx = -1; dx <= 1; dx++) for (let dz = -1; dz <= 1; dz++) put(x + dx, y + tall, z + dz, leaves);
    put(x, y + tall + 1, z, leaves, Kind.Glow);
    return;
  }
  if (biome.plant === "spruce") {
    for (let layer = 0; layer < 4; layer++) {
      const reach = layer === 3 ? 0 : layer % 2 === 0 ? 1.5 : 1;
      for (let dx = -1; dx <= 1; dx++) for (let dz = -1; dz <= 1; dz++) if (Math.hypot(dx, dz) <= reach) put(x + dx, y + tall - 1 + layer, z + dz, leaves, Kind.Leaves);
    }
    return;
  }
  for (let dx = -1; dx <= 1; dx++) {
    for (let dz = -1; dz <= 1; dz++) {
      for (let dy = 0; dy < 3; dy++) {
        const corner = Math.abs(dx) + Math.abs(dz) === 2;
        if ((corner && (dy === 2 || random() > 0.6)) || (dx === 0 && dz === 0 && dy === 0)) continue;
        put(x + dx, y + tall - 1 + dy, z + dz, leaves, Kind.Leaves);
      }
    }
  }
}
