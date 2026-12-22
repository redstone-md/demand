import { BufferAttribute, BufferGeometry, Color, CustomBlending, Group, Mesh, OneFactor, OneMinusSrcAlphaFactor, Points, ShaderMaterial, Sphere, Vector3 } from "three";

import { gsap } from "@/lib/motion/gsap";

import { airFragment, airVertex } from "./air-shader";
import { biomeFor } from "./biomes";
import { islandFragment, islandVertex } from "./island-shader";
import { meshLand, SUN } from "./mesher";
import { buildLand, randomFrom } from "./terrain";
import type { WorldIsland, WorldState } from "./types";

const PARTICLES = 46;

/** How each state looks; the island eases between these. */
const LOOKS: Record<WorldState, { uDay: number; uLit: number; uEmber: number; uEnergy: number; uLife: number }> = {
  online: { uDay: 1, uLit: 1, uEmber: 0, uEnergy: 0, uLife: 1 },
  asleep: { uDay: 0, uLit: 0.62, uEmber: 0, uEnergy: 0, uLife: 0 },
  busy: { uDay: 0.6, uLit: 0.8, uEmber: 0, uEnergy: 1, uLife: 0.3 },
  failed: { uDay: 0.1, uLit: 0.12, uEmber: 1, uEnergy: 0, uLife: 0 },
};

export interface Shared {
  uTime: { value: number };
  uFog: { value: Color };
  uAccent: { value: Color };
  /** Pixels a unit covers at distance one. */
  uScale: { value: number };
}

/** One server's island: its land, its air and the look its state gives them. */
export class Island {
  readonly group = new Group();
  readonly seat = new Vector3();
  /** 0 before it arrives and once it has left. */
  readonly presence = { value: 0 };
  private readonly own = {
    uDay: { value: 0 },
    uLit: { value: 0 },
    uEmber: { value: 0 },
    uEnergy: { value: 0 },
    uLife: { value: 0 },
    uSweep: { value: 0 },
    uFlash: { value: 0 },
    uHover: { value: 0 },
    uBuild: { value: 1 },
  };
  private readonly land: Mesh<BufferGeometry, ShaderMaterial>;
  private readonly air: Points<BufferGeometry, ShaderMaterial>;
  private readonly phase: number;
  private building: gsap.core.Timeline | null = null;
  private state: WorldState;

  constructor(
    public data: WorldIsland,
    shared: Shared,
    private readonly still: boolean,
  ) {
    const biome = biomeFor(data.game, data.tint ?? data.seed, data.preset);
    const land = buildLand(biome, data.seed);
    const random = randomFrom(`${data.seed}/air`);
    this.phase = random() * Math.PI * 2;
    this.state = data.state;
    const lamps = Array.from({ length: 4 }, (_, index) => new Vector3(...(land.lamps[index] ?? [0, -99, 0])));
    const lamp = new Color(...biome.lamp);
    this.land = new Mesh(
      meshLand(land),
      new ShaderMaterial({
        vertexShader: islandVertex,
        fragmentShader: islandFragment,
        uniforms: { ...shared, ...this.own, uSun: { value: new Vector3(...SUN).normalize() }, uLamp: { value: lamp }, uLamps: { value: lamps }, uWaterGlow: { value: biome.waterGlow ? 1 : 0 } },
      }),
    );
    const air = new BufferGeometry();
    air.setAttribute("position", new BufferAttribute(new Float32Array(PARTICLES * 3), 3));
    air.setAttribute("aSeed", new BufferAttribute(Float32Array.from({ length: PARTICLES * 4 }, random), 4));
    air.boundingSphere = new Sphere(new Vector3(), 24);
    this.air = new Points(
      air,
      new ShaderMaterial({
        vertexShader: airVertex,
        fragmentShader: airFragment,
        uniforms: { ...shared, ...this.own, uLamp: { value: lamp }, uChimney: { value: new Vector3(...land.chimney) } },
        transparent: true,
        depthWrite: false,
        blending: CustomBlending,
        blendSrc: OneFactor,
        blendDst: OneMinusSrcAlphaFactor,
      }),
    );
    this.group.add(this.land, this.air);
    this.wear(data.state, 0);
    if (still) this.presence.value = 1;
    else if (data.state !== "busy") gsap.fromTo(this.own.uBuild, { value: 0.12 }, { value: 1, duration: 2.1, ease: "power2.out" });
  }

  /** Whether this island can show the new data without being built again. */
  fits(next: WorldIsland): boolean {
    return (["game", "seed", "tint", "preset"] as const).every((key) => (next[key] ?? null) === (this.data[key] ?? null));
  }

  update(next: WorldIsland) {
    this.data = next;
    if (next.state === this.state) return;
    const arrived = this.state === "busy" && next.state === "online";
    this.state = next.state;
    this.wear(next.state, this.still ? 0 : 1.6);
    if (arrived && !this.still) gsap.fromTo(this.own.uFlash, { value: 1.3 }, { value: 0, duration: 1.8, ease: "power2.out" });
  }

  arrive(delay: number) {
    if (!this.still) gsap.to(this.presence, { value: 1, duration: 1.3, delay, ease: "back.out(1.3)" });
  }

  leave(done: () => void) {
    if (this.still) return done();
    gsap.to(this.presence, { value: 0, duration: 0.6, ease: "power2.in", onComplete: done });
  }

  hover(on: boolean) {
    gsap.to(this.own.uHover, { value: on ? 1 : 0, duration: 0.35, ease: "power2.out", overwrite: true });
  }

  frame(time: number, pointer: { x: number; y: number }) {
    const calm = 0.35 + this.own.uDay.value * 0.65;
    const lift = Math.sin(time * 0.7 + this.phase) * 0.55 * calm + this.own.uHover.value * 0.7;
    const sag = this.own.uEmber.value;
    this.group.position.set(this.seat.x, this.seat.y + lift - sag * 0.8 - (1 - this.presence.value) * 6, this.seat.z);
    this.group.rotation.set(pointer.y * 0.08, Math.sin(time * 0.22 + this.phase) * 0.14 * calm + pointer.x * 0.22, sag * 0.07);
    this.group.scale.setScalar(Math.max(0.0001, this.presence.value));
    this.group.visible = this.presence.value > 0.001;
  }

  dispose() {
    this.building?.kill();
    gsap.killTweensOf([this.presence, ...Object.values(this.own)]);
    for (const part of [this.land, this.air]) {
      part.geometry.dispose();
      part.material.dispose();
    }
  }

  private wear(state: WorldState, duration: number) {
    for (const [name, value] of Object.entries(LOOKS[state])) {
      gsap.to(this.own[name as keyof (typeof LOOKS)["online"]], { value, duration, ease: "power2.inOut", overwrite: true });
    }
    this.building?.kill();
    this.building = null;
    const { uBuild, uSweep } = this.own;
    if (state !== "busy") {
      gsap.to(uBuild, { value: 1, duration, ease: "power2.out", overwrite: true });
      return;
    }
    if (this.still) {
      uBuild.value = 0.72;
      uSweep.value = 0.6;
      return;
    }
    gsap.killTweensOf(uBuild);
    this.building = gsap
      .timeline({ repeat: -1 })
      .to(uBuild, { value: 0.5, duration: 1.4, ease: "power2.inOut" })
      .fromTo(uSweep, { value: 0 }, { value: 1.15, duration: 3.6, ease: "sine.inOut" }, 0.9)
      .to(uBuild, { value: 1, duration: 3, ease: "power1.inOut" }, 1.5)
      .to({}, { duration: 0.8 });
  }
}
