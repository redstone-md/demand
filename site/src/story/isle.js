import { AdditiveBlending, BoxGeometry, Color, Group, InstancedMesh, Matrix4, Mesh, MeshBasicMaterial, Quaternion, Sprite, SpriteMaterial, Vector3 } from "three";
import { blocks } from "./blocks.js";

/** Far enough for the wave to have passed every block. */
export const AWAKE = 86;
const WAKING = 1.5;
const PEOPLE = ["#ff8a65", "#64b5f6", "#ffd54f", "#ba68c8", "#4db6ac", "#f06292"].map((hex) => new Color(hex));
const box = new BoxGeometry(1, 1, 1);
const still = new Quaternion();

/** One server: a floating isle that is grey while it sleeps. */
export class Isle extends Group {
  constructor(name, model, glow, players = 0) {
    super();
    this.name = name;
    this.players = players;
    this.material = blocks();
    this.sway = new Group();
    this.body = new Mesh(model.geometry(), this.material);
    this.halo = new Sprite(new SpriteMaterial({ map: glow, color: "#2f9c6b", blending: AdditiveBlending, depthWrite: false, transparent: true }));
    this.halo.scale.setScalar(130);
    this.halo.position.set(0, -2, -30);
    this.halo.renderOrder = -1;
    this.sway.add(this.body);
    this.add(this.halo, this.sway);
    this.phase = name.length * 1.7 + players;
    this.awake = 0;
    this.goal = 0;
    if (players) this.settle(model);
  }

  settle(model) {
    const places = model.floor(19);
    const step = Math.floor(places.length / this.players);
    this.homes = Array.from({ length: this.players }, (_, i) => places[(i * step + 37) % places.length]);
    this.people = new InstancedMesh(box, new MeshBasicMaterial(), this.players * 2);
    for (let i = 0; i < this.players; i++) {
      this.people.setColorAt(i * 2, PEOPLE[i % PEOPLE.length]);
      this.people.setColorAt(i * 2 + 1, new Color("#ffe0bd"));
    }
    this.sway.add(this.people);
  }

  /** Lets the server start or stop; `at` is where the player lands. */
  wake(on, at) {
    if (at && on) this.material.uniforms.hit.value.copy(at);
    this.goal = on ? 1 : 0;
  }

  get lit() {
    return this.goal === 1;
  }

  update(time, seconds) {
    if (this.awake !== this.goal) {
      const step = seconds / WAKING;
      this.awake = this.goal > this.awake ? Math.min(1, this.awake + step) : Math.max(0, this.awake - step);
    }
    this.show(time, this.awake);
  }

  show(time, awake) {
    this.material.uniforms.wave.value = awake * AWAKE;
    this.halo.material.opacity = awake * 0.62;
    const lively = 0.35 + awake * 0.65;
    this.sway.position.y = Math.sin(time * 0.8 + this.phase) * 1.6 * lively;
    this.sway.rotation.z = Math.sin(time * 0.5 + this.phase) * 0.012 * lively;
    this.sway.rotation.x = Math.cos(time * 0.43 + this.phase) * 0.012 * lively;
    if (this.people) this.dance(time, awake);
  }

  dance(time, awake) {
    const size = Math.max(0, awake - 0.7) / 0.3;
    this.people.visible = size > 0;
    if (!size) return;
    const place = new Matrix4();
    this.homes.forEach(([x, y, z], i) => {
      const beat = time * (2.2 + (i % 3) * 0.5) + i * 2;
      const hop = Math.abs(Math.sin(beat)) * 1.3;
      const walk = Math.sin(time * 0.6 + i * 2.4) * 1.6;
      const at = new Vector3(x + walk, y + hop + size * 1.3, z);
      this.people.setMatrixAt(i * 2, place.compose(at, still, new Vector3(1.5, 2.6, 1.2).multiplyScalar(size)));
      at.y += size * 2.1;
      this.people.setMatrixAt(i * 2 + 1, place.compose(at, still, new Vector3(1.7, 1.7, 1.7).multiplyScalar(size)));
    });
    this.people.instanceMatrix.needsUpdate = true;
  }
}
