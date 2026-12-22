import { BufferAttribute, BufferGeometry, Sphere, Vector3 } from "three";

import { key, Kind, type Land, type Voxel } from "./terrain";

type Axis = [number, number, number];

/** Each side of a cube: its normal and the two directions that span it. */
const SIDES: { normal: Axis; u: Axis; v: Axis }[] = [
  { normal: [1, 0, 0], u: [0, 1, 0], v: [0, 0, 1] },
  { normal: [-1, 0, 0], u: [0, 0, 1], v: [0, 1, 0] },
  { normal: [0, 1, 0], u: [0, 0, 1], v: [1, 0, 0] },
  { normal: [0, -1, 0], u: [1, 0, 0], v: [0, 0, 1] },
  { normal: [0, 0, 1], u: [1, 0, 0], v: [0, 1, 0] },
  { normal: [0, 0, -1], u: [0, 1, 0], v: [1, 0, 0] },
];
const CORNERS: [number, number][] = [
  [-1, -1],
  [1, -1],
  [1, 1],
  [-1, 1],
];

/** Where the sun stands over every island; the shader lights sides from the same direction. */
export const SUN: Axis = [0.52, 0.68, 0.52];

const add = (a: Axis, b: Axis, scale = 1): Axis => [a[0] + b[0] * scale, a[1] + b[1] * scale, a[2] + b[2] * scale];

/**
 * One mesh for a whole island. Every corner carries the shade its neighbours cast on it, so the shader needs no
 * lights for depth, and the middle of its cube, so cubes can fly apart. Cubes no side of which shows are left out.
 */
export function meshLand({ voxels }: Land): BufferGeometry {
  const solid = (x: number, y: number, z: number) => {
    const hit = voxels.get(key(x, y, z));
    return hit !== undefined && hit.kind !== Kind.Water;
  };
  /** 1 in the sun, 0 behind another cube. */
  const sunlit = (from: Axis) => {
    for (let step = 0.7; step < 11; step += 0.45) {
      const [x, y, z] = add(from, SUN, step);
      if (solid(Math.round(x), Math.round(y), Math.round(z))) return Math.min(1, step / 14);
    }
    return 1;
  };
  const shown = [...voxels.values()].filter((voxel) => SIDES.some(({ normal: [x, y, z] }) => !hides(voxels.get(key(voxel.x + x, voxel.y + y, voxel.z + z)), voxel)));
  const faces = shown.length * 6;
  const position = new Float32Array(faces * 12);
  const normal = new Float32Array(faces * 12);
  const center = new Float32Array(faces * 12);
  const color = new Float32Array(faces * 12);
  /** Corner of the face in 0–1 for its pixels, its shade, and what kind of cube it is. */
  const detail = new Float32Array(faces * 16);
  const sun = new Float32Array(faces * 4);
  const index: number[] = [];
  let vertex = 0;
  for (const voxel of shown) {
    const middle: Axis = [voxel.x, voxel.y, voxel.z];
    for (const side of SIDES) {
      const outside = add(middle, side.normal);
      const shades = CORNERS.map(([cu, cv]) => {
        const a = solid(...add(outside, side.u, cu));
        const b = solid(...add(outside, side.v, cv));
        const c = solid(...add(add(outside, side.u, cu), side.v, cv));
        return a && b ? 0 : 3 - Number(a) - Number(b) - Number(c);
      });
      const first = vertex;
      CORNERS.forEach(([cu, cv], corner) => {
        const point = add(add(add(middle, side.normal, 0.5), side.u, cu / 2), side.v, cv / 2);
        position.set(point, vertex * 3);
        normal.set(side.normal, vertex * 3);
        center.set(middle, vertex * 3);
        color.set(voxel.color, vertex * 3);
        detail.set([(cu + 1) / 2, (cv + 1) / 2, shades[corner] / 3, voxel.kind], vertex * 4);
        // Taken a little inside the corner and off the side, so the cube does not shade itself.
        sun[vertex] = sunlit(add(add(add(middle, side.normal, 0.56), side.u, cu * 0.42), side.v, cv * 0.42));
        vertex++;
      });
      // The diagonal follows the shade; otherwise a corner's shadow bends the wrong way.
      const order = shades[0] + shades[2] > shades[1] + shades[3] ? [0, 1, 2, 0, 2, 3] : [1, 2, 3, 1, 3, 0];
      for (const offset of order) index.push(first + offset);
    }
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(position, 3));
  geometry.setAttribute("normal", new BufferAttribute(normal, 3));
  geometry.setAttribute("aCenter", new BufferAttribute(center, 3));
  geometry.setAttribute("aColor", new BufferAttribute(color, 3));
  geometry.setAttribute("aDetail", new BufferAttribute(detail, 4));
  geometry.setAttribute("aSun", new BufferAttribute(sun, 1));
  geometry.setIndex(index);
  // Cubes in flight leave the land's own bounds.
  geometry.boundingSphere = new Sphere(new Vector3(0, 0, 0), 24);
  return geometry;
}

function hides(neighbour: Voxel | undefined, voxel: Voxel): boolean {
  return neighbour !== undefined && (neighbour.kind !== Kind.Water || voxel.kind === Kind.Water);
}
