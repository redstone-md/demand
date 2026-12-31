import { BufferAttribute, BufferGeometry, Color } from "three";

/** Where the light comes from. It is baked, so an isle may only sway, not turn. */
const SUN = [-0.5, 0.72, 0.48];
const WATER = 1;
const REACH = 11;

/** Six sides of a block: the way out, the two ways along the side, and how much sky and sun a side gets. */
const SIDES = [
  { out: [0, 1, 0], u: [0, 0, 1], v: [1, 0, 0], sky: 1 },
  { out: [0, -1, 0], u: [1, 0, 0], v: [0, 0, 1], sky: 0.3 },
  { out: [1, 0, 0], u: [0, 1, 0], v: [0, 0, 1], sky: 0.62 },
  { out: [-1, 0, 0], u: [0, 0, 1], v: [0, 1, 0], sky: 0.7 },
  { out: [0, 0, 1], u: [1, 0, 0], v: [0, 1, 0], sky: 0.78 },
  { out: [0, 0, -1], u: [0, 1, 0], v: [1, 0, 0], sky: 0.55 },
].map((side) => ({ ...side, sun: Math.max(0, side.out.reduce((sum, value, i) => sum + value * SUN[i], 0)) }));
const CORNERS = [[0, 0], [1, 0], [1, 1], [0, 1]];

/** Reads models.bin; tools/models/export.py describes the file. */
export async function loadModels(url) {
  const data = await (await fetch(url)).arrayBuffer();
  const length = new DataView(data).getUint32(0, true);
  const head = JSON.parse(new TextDecoder().decode(new Uint8Array(data, 4, length)));
  const colours = [null, ...head.colours.map(([hex, jitter, kind, glow]) => ({ colour: new Color(hex), jitter, kind, glow }))];
  let at = 4 + length;
  const models = {};
  for (const [name, { size, count }] of Object.entries(head.models)) {
    models[name] = new Model(new Uint8Array(data, at, count * 4), size, colours);
    at += count * 4;
  }
  return models;
}

/** The blocks of one thing. In the file z goes up; here y does, and the front looks along +z. */
export class Model {
  constructor(blocks, [width, depth, height], colours) {
    this.colours = colours;
    this.size = [width + 2, height + 2, depth + 2];
    this.middle = [width / 2 + 1, height / 2 + 1, depth / 2 + 1];
    this.grid = new Uint8Array(this.size[0] * this.size[1] * this.size[2]);
    this.cells = [];
    for (let i = 0; i < blocks.length; i += 4) {
      const cell = [blocks[i] + 1, blocks[i + 2] + 1, depth - blocks[i + 1]];
      this.grid[this.index(...cell)] = blocks[i + 3];
      this.cells.push(cell);
    }
    this.air = this.flood();
  }

  index(x, y, z) {
    return x + this.size[0] * (y + this.size[1] * z);
  }

  /** The air around the model. The file leaves out what is inside, so an empty cell alone says nothing. */
  flood() {
    const [width, height, depth] = this.size;
    const air = new Uint8Array(this.grid.length);
    const steps = [1, -1, width, -width, width * height, -width * height];
    const open = [0];
    air[0] = 1;
    while (open.length) {
      const cell = open.pop();
      const x = cell % width;
      for (let i = 0; i < 6; i++) {
        const next = cell + steps[i];
        if (next < 0 || next >= width * height * depth || (i === 0 && x === width - 1) || (i === 1 && x === 0)) continue;
        if (air[next] || this.grid[next]) continue;
        air[next] = 1;
        open.push(next);
      }
    }
    return air;
  }

  open(x, y, z) {
    const [width, height, depth] = this.size;
    return x < 0 || y < 0 || z < 0 || x >= width || y >= height || z >= depth || this.air[this.index(x, y, z)] === 1;
  }

  /** 1 where the sun reaches a point, 0 in a shadow. */
  sunlight(x, y, z) {
    for (let step = 0; step < 60; step++) {
      const cell = [Math.floor(x), Math.floor(y), Math.floor(z)];
      if (cell[1] >= this.size[1]) return 1;
      if (!this.open(...cell)) return 0;
      x += SUN[0] * 0.8;
      y += SUN[1] * 0.8;
      z += SUN[2] * 0.8;
    }
    return 1;
  }

  /** The middle of the ground, at most `spread` from the middle: places where somebody can stand. */
  floor(spread) {
    const places = [];
    const [cx, , cz] = this.middle;
    for (const [x, y, z] of this.cells) {
      const kind = this.colours[this.grid[this.index(x, y, z)]].kind;
      if (kind || Math.hypot(x - cx, z - cz) > spread || y < 28 || y > 36) continue;
      let free = true;
      for (let up = 1; up < 5 && free; up++) free = this.open(x, y + up, z) && this.open(x, y + up, z + 1);
      if (free) places.push([x + 0.5 - cx, y + 1 - this.middle[1], z + 0.5 - cz]);
    }
    return places;
  }

  /** Every visible side with its light already on it: `light` holds sky, sun, lamps and water; the colour's alpha the glow. */
  geometry() {
    const positions = [];
    const colours = [];
    const lights = [];
    const index = [];
    const lamps = this.cells.flatMap((cell) => {
      const { glow, colour } = this.colours[this.grid[this.index(...cell)]];
      return glow > 1 ? [{ cell, glow: glow * (colour.r > 0.8 ? 1 : 0.7) }] : [];
    });
    for (const cell of this.cells) this.block(cell, lamps, { positions, colours, lights, index });
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
    geometry.setAttribute("tone", new BufferAttribute(new Uint8Array(colours), 4, true));
    geometry.setAttribute("light", new BufferAttribute(new Uint8Array(lights), 4, true));
    geometry.setIndex(new BufferAttribute(new Uint32Array(index), 1));
    geometry.computeBoundingSphere();
    return geometry;
  }

  block(cell, lamps, out) {
    const [x, y, z] = cell;
    const { colour, jitter, kind, glow } = this.colours[this.grid[this.index(x, y, z)]];
    const shade = 1 + jitter * (random(x, y, z) * 2 - 1);
    const tone = [colour.r, colour.g, colour.b].map((part) => Math.sqrt(Math.min(1, part * shade)) * 255);
    for (const side of SIDES) {
      const next = [x + side.out[0], y + side.out[1], z + side.out[2]];
      if (!this.open(...next)) continue;
      const lamp = glow ? 0 : this.lamplight(next, side.out, lamps);
      const first = out.positions.length / 3;
      const skies = CORNERS.map(([a, b]) => this.corner(next, side, a, b));
      CORNERS.forEach(([a, b], i) => {
        const corner = [0, 1, 2].map((k) => cell[k] + Math.max(0, side.out[k]) + side.u[k] * a + side.v[k] * b);
        const near = [0, 1, 2].map((k) => next[k] + 0.5 - side.out[k] * 0.4 + side.u[k] * (a - 0.5) * 0.9 + side.v[k] * (b - 0.5) * 0.9);
        const sun = side.sun ? side.sun * this.sunlight(...near) : 0;
        const sink = kind === WATER && side.out[1] > 0 ? 0.25 : 0;
        out.positions.push(corner[0] - this.middle[0], corner[1] - this.middle[1] - sink, corner[2] - this.middle[2]);
        out.colours.push(...tone, Math.min(255, glow * 50));
        out.lights.push(skies[i] * side.sky * 255, sun * 255, lamp * 255, kind === WATER && side.out[1] > 0 ? 255 : 0);
      });
      // The diagonal follows the darker corners, or the shade would show a seam.
      const turn = skies[0] + skies[2] < skies[1] + skies[3] ? 1 : 0;
      out.index.push(...[0, 1, 2, 0, 2, 3].map((i) => first + ((i + turn) % 4)));
    }
  }

  /** How open a corner of a side is, from 1 down to 0.4 in a nook. */
  corner(next, { u, v }, a, b) {
    const along = (first, second) => next.map((value, k) => value + u[k] * first * (a * 2 - 1) + v[k] * second * (b * 2 - 1));
    const left = !this.open(...along(1, 0));
    const right = !this.open(...along(0, 1));
    const far = left && right ? 1 : !this.open(...along(1, 1));
    return 1 - 0.2 * (left + right + far);
  }

  lamplight(at, out, lamps) {
    let light = 0;
    for (const { cell, glow } of lamps) {
      const way = cell.map((value, k) => value - at[k]);
      const far = Math.hypot(...way);
      if (far > REACH) continue;
      const facing = far < 0.1 ? 1 : Math.max(0, 0.25 + 0.75 * (way.reduce((sum, value, k) => sum + value * out[k], 0) / far));
      light += (glow * facing * (1 - far / REACH) ** 2) / 9;
    }
    return Math.min(1, light);
  }
}

function random(x, y, z) {
  const value = Math.sin(x * 12.9898 + y * 78.233 + z * 37.719) * 43758.5453;
  return value - Math.floor(value);
}
