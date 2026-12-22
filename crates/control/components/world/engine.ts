import { BufferAttribute, BufferGeometry, Color, CustomBlending, Mesh, OneFactor, OneMinusSrcAlphaFactor, PerspectiveCamera, Raycaster, Scene, ShaderMaterial, Sphere, Vector2, Vector3, WebGLRenderer } from "three";

import { skyFragment, skyVertex } from "./air-shader";
import { arrange, WIDTH } from "./arrange";
import { Island, type Shared } from "./island";
import type { WorldIsland } from "./types";

const FIELD = 26;
const TILT = 0.42;
const MAX_RATIO = 1.75;
/** Pixels between islands under which names would run into each other. */
const NAME_ROOM = 136;

export interface EngineHooks {
  /** Where each island's name goes, in pixels of the host. */
  place(id: string, x: number, y: number, shown: number): void;
  open(href: string): void;
}

/** Draws the islands into a canvas of its own inside `host` and stops whenever nobody can see it. */
export class Engine {
  private readonly renderer: WebGLRenderer;
  private readonly canvas = document.createElement("canvas");
  private readonly scene = new Scene();
  private readonly camera = new PerspectiveCamera(FIELD, 1, 1, 600);
  private readonly shared: Shared;
  private readonly sky: Mesh<BufferGeometry, ShaderMaterial>;
  private readonly islands = new Map<string, Island>();
  private readonly pointer = new Vector2();
  private readonly aim = new Vector2();
  private readonly raycaster = new Raycaster();
  private readonly cleanups: (() => void)[] = [];
  private hovered: Island | null = null;
  private request = 0;
  private last = 0;
  private onScreen = true;
  private lost = false;
  private size = { width: 0, height: 0 };

  constructor(
    private readonly host: HTMLElement,
    private readonly hooks: EngineHooks,
    private readonly still: boolean,
  ) {
    this.renderer = new WebGLRenderer({ canvas: this.canvas, alpha: true, antialias: true, powerPreference: "low-power" });
    this.renderer.setClearAlpha(0);
    this.canvas.className = "absolute inset-0 size-full";
    // A finger that moves up or down over the islands scrolls the page.
    this.canvas.style.touchAction = "pan-y";
    host.prepend(this.canvas);
    this.shared = { uTime: { value: 12 }, uFog: { value: token(host, "--background").convertSRGBToLinear() }, uAccent: { value: token(host, "--ring") }, uScale: { value: 1 } };
    const quad = new BufferGeometry();
    quad.setAttribute("position", new BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
    this.sky = new Mesh(
      quad,
      new ShaderMaterial({
        vertexShader: skyVertex,
        fragmentShader: skyFragment,
        uniforms: { uTime: this.shared.uTime, uAccent: this.shared.uAccent, uAspect: { value: 1 }, uDay: { value: 0 }, uDrift: { value: this.pointer } },
        transparent: true,
        depthTest: false,
        depthWrite: false,
        blending: CustomBlending,
        blendSrc: OneFactor,
        blendDst: OneMinusSrcAlphaFactor,
      }),
    );
    this.sky.frustumCulled = false;
    this.sky.renderOrder = -1;
    this.scene.add(this.sky);
    this.listen();
  }

  update(list: WorldIsland[]) {
    const wanted = new Map(list.map((data) => [data.id, data]));
    for (const [id, island] of this.islands) {
      const next = wanted.get(id);
      if (next && island.fits(next)) island.update(next);
      else this.remove(id, island);
    }
    let fresh = 0;
    const before = [...this.islands.keys()].join();
    for (const data of list) {
      if (this.islands.has(data.id)) continue;
      const island = new Island(data, this.shared, this.still);
      this.islands.set(data.id, island);
      this.scene.add(island.group);
      island.arrive(0.12 * fresh++);
    }
    const order = new Map(list.flatMap((data) => (this.islands.has(data.id) ? [[data.id, this.islands.get(data.id)!] as const] : [])));
    this.islands.clear();
    for (const [id, island] of order) this.islands.set(id, island);
    if (before !== [...this.islands.keys()].join()) this.seat();
    this.wake();
  }

  dispose() {
    cancelAnimationFrame(this.request);
    for (const cleanup of this.cleanups) cleanup();
    for (const island of this.islands.values()) island.dispose();
    this.scene.traverse((part) => {
      if (part instanceof Mesh) part.geometry.dispose();
    });
    this.sky.material.dispose();
    this.renderer.dispose();
    // Browsers allow few contexts; this one goes back at once, not when garbage is collected.
    this.renderer.forceContextLoss();
    this.canvas.remove();
  }

  private remove(id: string, island: Island) {
    this.islands.delete(id);
    if (this.hovered === island) this.hovered = null;
    island.leave(() => {
      this.scene.remove(island.group);
      island.dispose();
    });
  }

  private listen() {
    const on = <T extends EventTarget>(target: T, name: string, run: (event: never) => void) => {
      target.addEventListener(name, run as EventListener, { passive: name !== "webglcontextlost" });
      this.cleanups.push(() => target.removeEventListener(name, run as EventListener));
    };
    const resize = new ResizeObserver(() => this.resize());
    resize.observe(this.host);
    const sight = new IntersectionObserver(([entry]) => {
      this.onScreen = entry.isIntersecting;
      this.wake();
    });
    sight.observe(this.host);
    this.cleanups.push(() => (resize.disconnect(), sight.disconnect()));
    on(document, "visibilitychange", () => this.wake());
    on(this.canvas, "webglcontextlost", (event: Event) => {
      event.preventDefault();
      this.lost = true;
    });
    on(this.canvas, "webglcontextrestored", () => {
      this.lost = false;
      this.wake();
    });
    if (!this.still) {
      on(window, "pointermove", (event: PointerEvent) => {
        this.aim.set((event.clientX / window.innerWidth) * 2 - 1, (event.clientY / window.innerHeight) * 2 - 1);
      });
    }
    on(this.canvas, "pointermove", (event: PointerEvent) => event.pointerType === "mouse" && this.point(this.under(event)));
    on(this.canvas, "pointerleave", () => this.point(null));
    on(this.canvas, "click", (event: MouseEvent) => {
      const href = this.under(event)?.data.href;
      if (href) this.hooks.open(href);
    });
  }

  private under(event: MouseEvent): Island | null {
    const box = this.canvas.getBoundingClientRect();
    this.raycaster.setFromCamera(new Vector2(((event.clientX - box.left) / box.width) * 2 - 1, 1 - ((event.clientY - box.top) / box.height) * 2), this.camera);
    let nearest: Island | null = null;
    let best = Infinity;
    for (const island of this.islands.values()) {
      const hit = this.raycaster.ray.intersectSphere(new Sphere(island.group.position, 8), new Vector3());
      const distance = hit?.distanceTo(this.camera.position) ?? Infinity;
      if (distance < best) [nearest, best] = [island, distance];
    }
    return nearest;
  }

  private point(island: Island | null) {
    const next = island?.data.href ? island : null;
    if (next === this.hovered) return;
    this.hovered?.hover(false);
    next?.hover(true);
    this.hovered = next;
    this.canvas.style.cursor = next ? "pointer" : "";
    if (this.still) this.wake();
  }

  private resize() {
    const { clientWidth: width, clientHeight: height } = this.host;
    if (!width || !height) return;
    this.size = { width, height };
    const ratio = Math.min(window.devicePixelRatio || 1, MAX_RATIO);
    this.renderer.setPixelRatio(ratio);
    this.renderer.setSize(width, height, false);
    this.camera.aspect = width / height;
    this.sky.material.uniforms.uAspect.value = this.camera.aspect;
    this.shared.uScale.value = (height * ratio) / (2 * Math.tan((FIELD * Math.PI) / 360));
    this.seat();
    // Setting the size clears the canvas; without a frame at once it would blink.
    this.draw();
    this.wake();
  }

  private seat() {
    if (!this.size.width) return;
    const { seats, distance } = arrange([...this.islands.keys()], this.camera.aspect, FIELD);
    [...this.islands.values()].forEach((island, index) => island.seat.set(...seats[index]));
    this.camera.position.set(0, Math.sin(TILT) * distance, Math.cos(TILT) * distance);
    this.camera.lookAt(0, 0, 0);
    this.camera.updateProjectionMatrix();
  }

  private wake() {
    const seen = this.onScreen && !document.hidden && !this.lost;
    cancelAnimationFrame(this.request);
    this.request = 0;
    if (!seen) return;
    this.last = performance.now();
    this.request = requestAnimationFrame(this.tick);
  }

  private readonly tick = (now: number) => {
    const delta = Math.min(0.05, (now - this.last) / 1000);
    this.last = now;
    if (!this.still) {
      this.shared.uTime.value += delta;
      this.pointer.lerp(this.aim, 1 - Math.exp(-delta * 3.5));
      this.request = requestAnimationFrame(this.tick);
    }
    this.draw();
  };

  private draw() {
    if (!this.size.width || this.lost) return;
    let day = 0;
    for (const island of this.islands.values()) {
      island.frame(this.shared.uTime.value, this.pointer);
      if (island.data.state === "online") day = 1;
    }
    const sky = this.sky.material.uniforms.uDay;
    sky.value += (day - sky.value) * (this.still ? 1 : 0.03);
    this.camera.updateMatrixWorld();
    this.renderer.render(this.scene, this.camera);
    const named = this.islands.size === 1 || (WIDTH * this.size.height) / (2 * Math.tan((FIELD * Math.PI) / 360) * this.camera.position.length()) > NAME_ROOM;
    for (const [id, island] of this.islands) {
      const spot = new Vector3(island.group.position.x, island.seat.y - 7.5, island.group.position.z + 4).project(this.camera);
      this.hooks.place(id, ((spot.x + 1) / 2) * this.size.width, ((1 - spot.y) / 2) * this.size.height, named ? island.presence.value : 0);
    }
  }
}

/** A theme colour. The browser turns any notation into pixels, which is the form three understands. */
function token(host: HTMLElement, name: string): Color {
  const probe = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!probe) return new Color(0, 0, 0);
  probe.fillStyle = getComputedStyle(host).getPropertyValue(name).trim();
  probe.fillRect(0, 0, 1, 1);
  const [red, green, blue] = probe.getImageData(0, 0, 1, 1).data;
  return new Color(red / 255, green / 255, blue / 255);
}
