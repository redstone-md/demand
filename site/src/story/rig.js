import { MathUtils, PerspectiveCamera, Vector3 } from "three";

const SPREAD = Math.tan(MathUtils.degToRad(14));
export const smooth = (from, to, value) => MathUtils.smoothstep(value, from, to);

/**
 * The views of the story. `x, y, z` is the middle of what matters and `wide, tall` how much of it must be seen;
 * the caption's part of the window stays free.
 */
const SHOTS = [
  { at: 0, x: 2, y: 2, z: 0, wide: 184, tall: 160, yaw: 0, pitch: 13 },
  { at: 0.2, x: -54, y: -48, z: 40, wide: 76, tall: 72, yaw: -16, pitch: 20 },
  { at: 0.36, x: -54, y: -48, z: 40, wide: 72, tall: 70, yaw: -6, pitch: 24 },
  { at: 0.47, x: -14, y: -76, z: 40, wide: 158, tall: 142, yaw: 6, pitch: 9 },
  { at: 0.61, x: -10, y: -76, z: 40, wide: 158, tall: 142, yaw: 0, pitch: 8 },
  { at: 0.7, x: 60, y: -78, z: 40, wide: 164, tall: 142, yaw: -5, pitch: 8 },
  { at: 0.81, x: 62, y: -78, z: 40, wide: 164, tall: 142, yaw: 2, pitch: 9 },
  { at: 0.95, x: 0, y: -9, z: 0, wide: 392, tall: 168, yaw: 0, pitch: 12 },
];
/** A phone cuts the isles at the edge of the first view, and stacks them in the last. */
const NARROW = SHOTS.with(0, { ...SHOTS[0], wide: 128, tall: 128 }).with(7, { ...SHOTS[7], y: -4, wide: 186, tall: 222 });

/** The camera follows the progress of the story and leans a little after the pointer. */
export class Rig {
  camera = new PerspectiveCamera(28, 1, 5, 2600);

  resize(width, height) {
    this.narrow = width / height < 0.85;
    // The part of the window the picture may use: beside the words, or below them.
    this.room = this.narrow ? { x: 0, y: 0.38, w: 1, h: 0.58 } : { x: 0.4, y: 0.06, w: 0.6, h: 0.9 };
    this.aspect = width / height;
  }

  portrait(radius) {
    const { camera } = this;
    camera.position.set(-0.6, 1.3, 3.5).multiplyScalar(radius);
    camera.lookAt(0, 0, 0);
    camera.setViewOffset(1, 1, 0, 0, 1, 1);
  }

  update(progress, look) {
    const shots = this.narrow ? NARROW : SHOTS;
    let i = 0;
    while (i < shots.length - 2 && progress > shots[i + 1].at) i++;
    const t = smooth(shots[i].at, shots[i + 1].at, progress);
    const view = (key) => MathUtils.lerp(shots[i][key], shots[i + 1][key], t);
    // The last view has its words above the isles, so it may use the whole width.
    const open = this.narrow ? 0 : smooth(0.83, 0.95, progress);
    const room = {
      x: this.room.x * (1 - open),
      y: MathUtils.lerp(this.room.y, 0.34, open),
      w: MathUtils.lerp(this.room.w, 1, open),
      h: MathUtils.lerp(this.room.h, 0.66, open),
    };
    const height = Math.max(view("tall") / room.h, view("wide") / (this.aspect * room.w));
    const distance = height / 2 / SPREAD;
    const yaw = MathUtils.degToRad(view("yaw") + look.x * 3);
    const pitch = MathUtils.degToRad(view("pitch") + look.y * 2);
    const { camera } = this;
    const middle = new Vector3(view("x"), view("y"), view("z"));
    camera.position.set(Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)).multiplyScalar(distance).add(middle);
    camera.lookAt(middle);
    camera.setViewOffset(this.aspect, 1, (0.5 - (room.x + room.w / 2)) * this.aspect, 0.5 - (room.y + room.h / 2), this.aspect, 1);
    return distance;
  }
}
