import { gsap } from "@/lib/motion/gsap";

import { bannerFragment, bannerVertex } from "./banner-shader";
import type { WorldState } from "./types";

const MAX_RATIO = 1.5;

type Look = Record<"uNight" | "uBusy" | "uFailed" | "uLive", number>;

const LOOKS: Record<WorldState, Look> = {
  online: { uNight: 0, uBusy: 0, uFailed: 0, uLive: 1 },
  asleep: { uNight: 1, uBusy: 0, uFailed: 0, uLive: 0 },
  busy: { uNight: 0.35, uBusy: 1, uFailed: 0, uLive: 0 },
  failed: { uNight: 0, uBusy: 0, uFailed: 1, uLive: 0 },
};

/** Draws one picture through the banner shader. Plain WebGL: a server page needs no three.js for one rectangle. */
export class BannerGl {
  private readonly gl: WebGLRenderingContext;
  private readonly look = { ...LOOKS.asleep, uBurst: 0, uSweep: 0 };
  private readonly drift = { x: 0, y: 0 };
  private readonly aim = { x: 0, y: 0 };
  private readonly uniforms = new Map<string, WebGLUniformLocation | null>();
  private readonly cleanups: (() => void)[] = [];
  private program: WebGLProgram | null = null;
  private sweep: gsap.core.Tween | null = null;
  private state: WorldState | null = null;
  private request = 0;
  private last = 0;
  private time = 20;
  private onScreen = true;

  /** Throws without WebGL. `picture` must be loaded; the canvas shows itself after the first frame. */
  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly picture: HTMLImageElement,
    /** The picture on the page, whose `object-position` the canvas follows. */
    private readonly under: HTMLElement,
    private readonly still: boolean,
  ) {
    const gl = canvas.getContext("webgl", { alpha: false, antialias: false, powerPreference: "low-power" });
    if (!gl) throw new Error("WebGL is not available");
    this.gl = gl;
    this.prepare();
    this.listen();
  }

  show(state: WorldState) {
    if (state === this.state) return;
    const first = this.state === null;
    const arrived = this.state === "busy" && state === "online";
    this.state = state;
    gsap.to(this.look, { ...LOOKS[state], duration: first || this.still ? 0 : 1.5, ease: "power2.inOut", overwrite: "auto" });
    if (state === "busy" && !this.sweep) {
      if (this.still) this.look.uSweep = 0.55;
      else this.sweep = gsap.fromTo(this.look, { uSweep: 0 }, { uSweep: 1, duration: 3.4, ease: "sine.inOut", repeat: -1, repeatDelay: 0.5, overwrite: false });
    } else if (state !== "busy") {
      this.sweep?.kill();
      this.sweep = null;
      if (!this.still) gsap.to(this.look, { uSweep: 1, duration: 1, ease: "power2.out", overwrite: "auto" });
    }
    if (arrived && !this.still) gsap.fromTo(this.look, { uBurst: 1 }, { uBurst: 0, duration: 1.8, ease: "power2.out", overwrite: false });
    this.wake();
  }

  dispose() {
    cancelAnimationFrame(this.request);
    gsap.killTweensOf(this.look);
    for (const cleanup of this.cleanups) cleanup();
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }

  /** Compiles and uploads; runs again after the browser takes the context away and gives it back. */
  private prepare() {
    const { gl } = this;
    const program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, bannerVertex], [gl.FRAGMENT_SHADER, bannerFragment]] as const) {
      const shader = gl.createShader(type);
      if (!shader) throw new Error("no shader");
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
      gl.deleteShader(shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "shader");
    gl.useProgram(program);
    this.program = program;
    this.uniforms.clear();
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const place = gl.getAttribLocation(program, "aPlace");
    gl.enableVertexAttribArray(place);
    gl.vertexAttribPointer(place, 2, gl.FLOAT, false, 0, 0);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, this.picture);
    // Pictures of any size: no mipmaps and no repeat.
    for (const wrap of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, wrap, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  }

  private listen() {
    const on = (target: EventTarget, name: string, run: (event: never) => void) => {
      target.addEventListener(name, run as EventListener);
      this.cleanups.push(() => target.removeEventListener(name, run as EventListener));
    };
    const resize = new ResizeObserver(() => this.draw());
    resize.observe(this.canvas);
    const sight = new IntersectionObserver(([entry]) => {
      this.onScreen = entry.isIntersecting;
      this.wake();
    });
    sight.observe(this.canvas);
    this.cleanups.push(() => (resize.disconnect(), sight.disconnect()));
    on(document, "visibilitychange", () => this.wake());
    on(this.canvas, "webglcontextlost", (event: Event) => {
      event.preventDefault();
      this.program = null;
      this.canvas.style.opacity = "0";
    });
    on(this.canvas, "webglcontextrestored", () => {
      this.prepare();
      this.wake();
    });
    if (!this.still) {
      on(window, "pointermove", (event: PointerEvent) => {
        this.aim.x = (event.clientX / window.innerWidth) * 2 - 1;
        this.aim.y = 1 - (event.clientY / window.innerHeight) * 2;
      });
    }
  }

  private wake() {
    cancelAnimationFrame(this.request);
    if (!this.onScreen || document.hidden || !this.program) return;
    this.last = performance.now();
    this.request = requestAnimationFrame(this.tick);
  }

  private readonly tick = (now: number) => {
    const delta = Math.min(0.05, (now - this.last) / 1000);
    this.last = now;
    if (!this.still) {
      this.time += delta;
      // Without a pointer, as on a phone, the picture still sways a little.
      const ease = 1 - Math.exp(-delta * 3);
      this.drift.x += (this.aim.x + Math.sin(this.time * 0.35) * 0.5 - this.drift.x) * ease;
      this.drift.y += (this.aim.y + Math.cos(this.time * 0.27) * 0.4 - this.drift.y) * ease;
      this.request = requestAnimationFrame(this.tick);
    }
    this.draw();
  };

  private draw() {
    const { gl, canvas, picture } = this;
    const { clientWidth: width, clientHeight: height } = canvas;
    if (!this.program || !width || !height || !this.state) return;
    const ratio = Math.min(window.devicePixelRatio || 1, MAX_RATIO);
    const [across, down] = [Math.round(width * ratio), Math.round(height * ratio)];
    if (canvas.width !== across || canvas.height !== down) [canvas.width, canvas.height] = [across, down];
    gl.viewport(0, 0, across, down);
    const [left, top] = getComputedStyle(this.under).objectPosition.split(" ").map((part) => (part.endsWith("%") ? Number.parseFloat(part) / 100 : 0.5));
    gl.uniform2f(this.at("uSize"), width, height);
    gl.uniform2f(this.at("uPictureSize"), picture.naturalWidth, picture.naturalHeight);
    gl.uniform2f(this.at("uAnchor"), left, top ?? 0.5);
    gl.uniform2f(this.at("uDrift"), this.drift.x, this.drift.y);
    gl.uniform3f(this.at("uAccent"), 0.36, 0.92, 0.6);
    gl.uniform1f(this.at("uTime"), this.time);
    for (const [name, value] of Object.entries(this.look)) if (name.startsWith("u")) gl.uniform1f(this.at(name), value);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    canvas.style.opacity = "1";
  }

  private at(name: string): WebGLUniformLocation | null {
    if (!this.uniforms.has(name) && this.program) this.uniforms.set(name, this.gl.getUniformLocation(this.program, name));
    return this.uniforms.get(name) ?? null;
  }
}
