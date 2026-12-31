import { Group, Mesh, MathUtils, Vector3, WebGLRenderer } from "three";
import { blocks, shared } from "./blocks.js";
import { AWAKE, Isle } from "./isle.js";
import { loadModels } from "./model.js";
import { Rig, smooth } from "./rig.js";
import { beam, Comet, glowTexture, stars } from "./sky.js";

/** Where every isle floats: on the first screen, on the last one, and on the last one of a phone. */
const PLACES = {
  fjord: [[4, 2, 30], [-40, -42, 5], [0, 0, 0]],
  factory: [[-54, -48, 40], [-120, -42, 0], [-62, -72, 0]],
  desert: [[72, -34, 15], [40, -42, 5], [62, -72, 0]],
  deep: [[-50, 48, -40], [-166, 30, -10], [-62, 0, 0]],
  road: [[58, 50, -45], [84, 30, 0], [62, 0, 0]],
  snow: [[-28, 190, -230], [0, 30, 0], [0, 72, 0]],
  moon: [[150, 10, -200], [-84, 30, 0], [-62, 72, 0]],
  forest: [[60, 210, -330], [166, 30, -10], [62, 72, 0]],
  mine: [[-80, 200, -190], [120, -42, 0], [0, -72, 0]],
};
/** The isle the story follows. */
const HERO = "factory";
const HOME = new Vector3(-54, -124, 40);
const CLOUD = new Vector3(30, -124, 40);
const VAULT = new Vector3(106, -108, 40);
const LIFT = 76;
const VISIT = 9;

/** The whole scene, drawn for a moment of the story. */
export class World {
  static async open(canvas, url, players) {
    return new World(canvas, await loadModels(url), players);
  }

  constructor(canvas, models, players) {
    this.renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
    this.scene = new Group();
    this.rig = new Rig();
    this.glow = glowTexture();
    this.time = 0;
    this.look = { x: 0, y: 0 };
    this.isles = Object.entries(PLACES).map(([name, place]) => {
      const isle = new Isle(name, models[name], this.glow, players[name]);
      isle.position.set(...place[0]);
      isle.places = place.map((spot) => new Vector3(...spot));
      return isle;
    });
    this.hero = this.isles.find((isle) => isle.name === HERO);
    this.stars = stars();
    this.scene.add(this.stars, ...this.isles);
    this.machines(models);
    this.comets = [];
    this.arrival = new Comet(this.glow, "#ffc46b", 40);
    this.leaving = Array.from({ length: this.hero.players }, () => new Comet(this.glow, "#ffc46b", 18));
    this.scene.add(this.arrival, ...this.leaving);
  }

  machines(models) {
    const thing = (name, place, turn) => {
      const mesh = new Mesh(models[name].geometry(), blocks());
      mesh.position.copy(place);
      mesh.rotation.y = turn;
      mesh.material.uniforms.hit.value.set(0, 0, 20);
      this.scene.add(mesh);
      return mesh;
    };
    this.home = thing("tower", HOME, 0.42);
    this.cloud = thing("cloud", CLOUD, 0);
    this.vault = thing("vault", VAULT, -0.3);
    this.beam = beam();
    this.copy = new Mesh(this.hero.body.geometry, blocks());
    this.copy.material.uniforms.ghost.value = 1;
    this.scene.add(this.beam, this.copy);
  }

  resize(width, height, ratio) {
    this.renderer.setPixelRatio(ratio);
    this.renderer.setSize(width, height, false);
    this.stars.material.uniforms.ratio.value = ratio;
    this.rig.resize(width, height);
  }

  /** A player flies to an isle and wakes it. */
  join(isle) {
    if (isle.lit || isle.coming) return;
    isle.coming = true;
    const comet = new Comet(this.glow);
    this.scene.add(comet);
    const to = isle.position.clone().add(new Vector3(0, 8, 14));
    this.comets.push({ comet, isle, to, from: to.clone().add(new Vector3(-90, 120, 60)), t: 0 });
  }

  draw(progress, seconds, look) {
    this.move(progress, seconds, look);
    this.renderer.render(this.scene, this.rig.camera);
  }

  move(progress, seconds, look) {
    this.stand(progress);
    this.time += seconds;
    shared.time.value = this.time;
    this.look.x += (look.x - this.look.x) * Math.min(1, seconds * 4);
    this.look.y += (look.y - this.look.y) * Math.min(1, seconds * 4);
    this.visits(progress, seconds);
    this.tell(progress);
    const distance = this.rig.update(progress, this.look);
    shared.haze.value.x = distance + 30;
  }

  /** The isles make room for the middle of the story and gather for its end. */
  stand(progress) {
    const away = smooth(0.34, 0.45, progress) * (1 - smooth(0.83, 0.9, progress));
    const last = smooth(0.84, 0.94, progress);
    const { narrow } = this.rig;
    for (const { name, position, places } of this.isles) {
      position.lerpVectors(places[0], places[narrow ? 2 : 1], last);
      position.y += away * (narrow ? 230 : 110);
      // On a phone these two would float behind the words.
      if (narrow && (name === "deep" || name === "road")) position.y += (1 - last) * 200;
    }
  }

  visits(progress, seconds) {
    this.comets = this.comets.filter((visit) => {
      visit.t += seconds / 1.1;
      visit.comet.fly(visit.from, visit.to, 18, visit.t);
      if (visit.t >= 1 && visit.isle.coming) {
        visit.isle.coming = false;
        visit.isle.wake(true, visit.to.clone().sub(visit.isle.position));
        visit.isle.until = this.time + VISIT;
      }
      if (visit.t < 1.25) return true;
      this.scene.remove(visit.comet);
      return false;
    });
    const finale = smooth(0.84, 0.94, progress);
    this.isles.forEach((isle, i) => {
      if (finale > (i + 1) / (this.isles.length + 2)) {
        isle.wake(true);
        isle.until = this.time + 2;
      } else if (isle.lit && this.time > isle.until) isle.wake(false);
      isle.update(this.time, seconds);
    });
  }

  /** What the story itself does: everything here follows from the progress alone, so scrolling back undoes it. */
  tell(progress) {
    const { hero } = this;
    const between = (from, to) => smooth(from, to, progress);
    const move = between(0.54, 0.64);
    const back = between(0.85, 0.94);
    const above = new Vector3().lerpVectors(HOME, CLOUD, move);
    above.y += LIFT + Math.sin(move * Math.PI) * 14;
    hero.position.lerpVectors(above, hero.places[this.rig.narrow ? 2 : 1], back);

    const landing = new Vector3(-6, 6, 16);
    const target = hero.position.clone().add(landing);
    this.arrival.fly(target.clone().add(new Vector3(-70, 95, 50)), target, 14, progress > 0.36 ? 0 : (progress - 0.2) / 0.08);
    if (progress > 0.14 && progress < 0.86) {
      const awake = between(0.275, 0.36) * (1 - between(0.735, 0.785));
      hero.awake = hero.goal = 0;
      hero.material.uniforms.hit.value.copy(landing);
      hero.show(this.time, awake);
      hero.told = awake > 0.6 ? "playing" : awake > 0 && progress < 0.4 ? "waking" : "asleep";
    } else hero.told = undefined;

    this.leaving.forEach((comet, i) => {
      const from = hero.position.clone().add(new Vector3((i - 1) * 12, 4, 8));
      comet.fly(from, from.clone().add(new Vector3(60 + i * 30, 90 + i * 12, -40)), 10, (progress - 0.7 - i * 0.008) / 0.05);
    });

    const power = between(0.4, 0.46) * (1 - between(0.52, 0.545));
    const rented = between(0.525, 0.585) * (1 - between(0.8, 0.85));
    const stored = between(0.745, 0.825);
    this.light(this.home, 0.001 + between(0.36, 0.44) - between(0.84, 0.9), power);
    this.light(this.cloud, rented, rented);
    this.light(this.vault, between(0.62, 0.7) - between(0.86, 0.92), between(0.63, 0.7));
    this.cloud.position.y = CLOUD.y + Math.sin(this.time * 0.7) * 1.2;

    const under = move < 0.5 ? power : between(0.62, 0.65) * (1 - between(0.73, 0.77));
    this.beam.material.uniforms.power.value = under;
    this.beam.position.set(hero.position.x, (move < 0.5 ? -88 : -90), HOME.z);
    this.beam.scale.y = 34;

    this.copy.visible = stored > 0 && stored < 1;
    this.copy.position.lerpVectors(hero.position, VAULT, stored);
    this.copy.position.y += Math.sin(stored * Math.PI) * 34;
    this.copy.position.z += Math.sin(stored * Math.PI) * 30;
    this.copy.scale.setScalar(MathUtils.lerp(0.75, 0.12, stored));
    this.copy.material.uniforms.wave.value = AWAKE;
  }

  /** A machine grows in and lights up. */
  light(thing, size, power) {
    thing.visible = size > 0.01;
    thing.scale.setScalar(Math.max(0.001, size) * 0.95);
    thing.material.uniforms.wave.value = power * AWAKE;
  }

  /** Where the name of an isle belongs, in parts of the window. */
  label(isle) {
    const point = new Vector3(0, -30, 10).add(isle.position).project(this.rig.camera);
    return { x: point.x / 2 + 0.5, y: 0.5 - point.y / 2 };
  }

  /** One model alone on nothing, for a picture. */
  portrait(name) {
    const model = this.isles.find((isle) => isle.name === name) ?? this[name];
    if (model instanceof Isle) model.wake(true);
    for (let i = 0; i < 40; i++) this.move(0, 0.05, { x: 0, y: 0 });
    for (const thing of this.scene.children) thing.visible = thing === model;
    if (model instanceof Isle) model.halo.visible = false;
    else this.light(model, 1, 1);
    model.position.set(0, 0, 0);
    this.rig.portrait((model.body ?? model).geometry.boundingSphere.radius);
    this.renderer.render(this.scene, this.rig.camera);
  }
}
