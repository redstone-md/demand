import { gsap } from "@/lib/motion/gsap";

import { link } from "./program";
import { wallFragment, wallVertex } from "./wall-shader";

const CARDS = 12;
const PITCH = (Math.PI * 2) / CARDS;
/** Strips a card is bent from. */
const STRIPS = 24;
const MAX_RATIO = 1.75;
/** Radians a second when nobody touches the wall. */
const PACE = 0.07;

interface Card {
  texture: WebGLTexture;
  shown: { value: number };
}

/** Turns a ring of game covers slowly around the viewer and stops whenever nobody can see it. */
export class WallGl {
  private readonly gl: WebGL2RenderingContext;
  private readonly uniforms = new Map<string, WebGLUniformLocation | null>();
  private readonly cleanups: (() => void)[] = [];
  private readonly lean = { x: 0, y: 0 };
  private readonly aim = { x: 0, y: 0 };
  private cards: Card[] = [];
  private program: WebGLProgram | null = null;
  private turn = 0;
  private speed = PACE;
  private grip: { id: number; x: number; time: number } | null = null;
  private request = 0;
  private last = 0;
  private time = 0;
  private onScreen = true;

  /** Throws without WebGL 2, which mipmaps for pictures of any size need. */
  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly still: boolean,
  ) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: true, powerPreference: "low-power" });
    if (!gl) throw new Error("WebGL 2 is not available");
    this.gl = gl;
    this.prepare();
    this.listen();
  }

  /** `pictures` must be loaded; fewer than the wall holds repeat. */
  show(pictures: HTMLImageElement[]) {
    if (!pictures.length) return;
    const textures = pictures.slice(0, CARDS).map((picture) => this.upload(picture));
    this.cards = Array.from({ length: CARDS }, (_, index) => ({ texture: textures[index % textures.length], shown: { value: this.still ? 1 : 0 } }));
    if (!this.still) {
      this.cards.forEach((card, index) => gsap.to(card.shown, { value: 1, duration: 1.1, delay: Math.min(index, CARDS - index) * 0.12, ease: "power2.out" }));
      gsap.from(this, { turn: -1.1, duration: 2.2, ease: "power3.out" });
    }
    this.wake();
  }

  dispose() {
    cancelAnimationFrame(this.request);
    gsap.killTweensOf([this, ...this.cards.map((card) => card.shown)]);
    for (const cleanup of this.cleanups) cleanup();
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }

  private prepare() {
    const { gl } = this;
    this.program = link(gl, wallVertex, wallFragment);
    const strip = Array.from({ length: STRIPS + 1 }, (_, index) => [index / STRIPS, 0, index / STRIPS, 1]).flat();
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(strip), gl.STATIC_DRAW);
    const spot = gl.getAttribLocation(this.program, "aSpot");
    gl.enableVertexAttribArray(spot);
    gl.vertexAttribPointer(spot, 2, gl.FLOAT, false, 0, 0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
  }

  private upload(picture: HTMLImageElement): WebGLTexture {
    const { gl } = this;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, picture);
    for (const wrap of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, wrap, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    return texture;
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
    // A decoration: when the browser takes the context, the page goes on without it.
    on(this.canvas, "webglcontextlost", () => {
      this.program = null;
      this.canvas.style.opacity = "0";
    });
    on(this.canvas, "pointerdown", (event: PointerEvent) => this.hold(event));
    on(this.canvas, "pointermove", (event: PointerEvent) => this.drag(event));
    for (const name of ["pointerup", "pointercancel"]) on(this.canvas, name, () => (this.grip = null));
    if (!this.still) {
      on(window, "pointermove", (event: PointerEvent) => {
        this.aim.x = (event.clientX / window.innerWidth) * 2 - 1;
        this.aim.y = 1 - (event.clientY / window.innerHeight) * 2;
      });
    }
  }

  private hold(event: PointerEvent) {
    gsap.killTweensOf(this);
    this.canvas.setPointerCapture(event.pointerId);
    this.grip = { id: event.pointerId, x: event.clientX, time: event.timeStamp };
    this.speed = 0;
  }

  private drag(event: PointerEvent) {
    if (this.grip?.id !== event.pointerId) return;
    const moved = ((event.clientX - this.grip.x) / this.canvas.clientHeight) * 1.1;
    const seconds = Math.max(0.008, (event.timeStamp - this.grip.time) / 1000);
    this.turn += moved;
    this.speed = Math.max(-4, Math.min(4, moved / seconds));
    this.grip = { id: event.pointerId, x: event.clientX, time: event.timeStamp };
    if (this.still) this.draw();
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
      if (!this.grip) {
        // A throw slows down to the wall's own pace, in the direction it was thrown.
        const pace = this.speed < 0 ? -PACE : PACE;
        this.speed += (pace - this.speed) * (1 - Math.exp(-delta * 1.8));
        this.turn += this.speed * delta;
      }
      const ease = 1 - Math.exp(-delta * 3);
      this.lean.x += (this.aim.x - this.lean.x) * ease;
      this.lean.y += (this.aim.y - this.lean.y) * ease;
      this.request = requestAnimationFrame(this.tick);
    }
    this.draw();
  };

  private draw() {
    const { gl, canvas } = this;
    const { clientWidth: width, clientHeight: height } = canvas;
    if (!this.program || !width || !height || !this.cards.length) return;
    const ratio = Math.min(window.devicePixelRatio || 1, MAX_RATIO);
    const [across, down] = [Math.round(width * ratio), Math.round(height * ratio)];
    if (canvas.width !== across || canvas.height !== down) [canvas.width, canvas.height] = [across, down];
    gl.viewport(0, 0, across, down);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    const aspect = width / height;
    gl.uniform1f(this.at("uAspect"), aspect);
    // A narrow frame steps back so the neighbours still show.
    gl.uniform1f(this.at("uFocal"), Math.max(2, Math.min(3.1, aspect * 2.7)));
    gl.uniform1f(this.at("uTime"), this.time);
    gl.uniform2f(this.at("uLean"), -this.lean.x, -this.lean.y);
    gl.uniform3f(this.at("uAccent"), 0.36, 0.92, 0.6);
    this.cards.forEach((card, index) => {
      const angle = wrap(index * PITCH + this.turn);
      if (Math.abs(angle) > 1.45) return;
      const near = Math.max(0, Math.min(1, (0.62 - Math.abs(angle)) / 0.42));
      gl.bindTexture(gl.TEXTURE_2D, card.texture);
      gl.uniform1f(this.at("uAngle"), angle);
      gl.uniform1f(this.at("uWake"), near * near * (3 - 2 * near));
      gl.uniform1f(this.at("uShown"), card.shown.value);
      for (const flip of [1, 0]) {
        gl.uniform1f(this.at("uFlip"), flip);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, (STRIPS + 1) * 2);
      }
    });
    canvas.style.opacity = "1";
  }

  private at(name: string): WebGLUniformLocation | null {
    if (!this.program) return null;
    if (!this.uniforms.has(name)) this.uniforms.set(name, this.gl.getUniformLocation(this.program, name));
    return this.uniforms.get(name) ?? null;
  }
}

/** An angle as its equal between -π and π. */
const wrap = (angle: number) => angle - Math.PI * 2 * Math.round(angle / (Math.PI * 2));
