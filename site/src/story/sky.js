import { AdditiveBlending, BufferAttribute, BufferGeometry, CanvasTexture, Color, CylinderGeometry, Group, Mesh, Points, ShaderMaterial, Sprite, SpriteMaterial, Vector3 } from "three";
import { shared } from "./blocks.js";

/** A soft round light. */
export function glowTexture() {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 128;
  const paint = canvas.getContext("2d");
  const light = paint.createRadialGradient(64, 64, 0, 64, 64, 64);
  for (let i = 0; i <= 10; i++) light.addColorStop(i / 10, `rgba(255,255,255,${(1 - i / 10) ** 2.2})`);
  paint.fillStyle = light;
  paint.fillRect(0, 0, 128, 128);
  return new CanvasTexture(canvas);
}

/** Stars around the camera. */
export function stars(count = 900) {
  const place = new Float32Array(count * 3);
  const size = new Float32Array(count);
  const way = new Vector3();
  for (let i = 0; i < count; i++) {
    way.randomDirection().multiplyScalar(1400);
    place.set([way.x, way.y, -Math.abs(way.z) - 200], i * 3);
    size[i] = Math.random() ** 3 * 2.4 + 0.8;
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(place, 3));
  geometry.setAttribute("size", new BufferAttribute(size, 1));
  const material = new ShaderMaterial({
    transparent: true,
    depthWrite: false,
    uniforms: { time: shared.time, ratio: { value: 1 } },
    vertexShader: `attribute float size; uniform float time; uniform float ratio; varying float vLight;
      void main() { vLight = 0.45 + 0.35 * sin(time * 0.9 + position.x); gl_PointSize = size * ratio; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`,
    fragmentShader: `varying float vLight; void main() { gl_FragColor = vec4(0.72, 0.9, 0.82, vLight); }`,
  });
  return new Points(geometry, material);
}

/** The light in which an isle rests above its machine, with rings that rise. */
export function beam() {
  const material = new ShaderMaterial({
    transparent: true,
    depthWrite: false,
    blending: AdditiveBlending,
    uniforms: { time: shared.time, power: { value: 0 } },
    vertexShader: `varying vec2 vUv; varying float vEdge;
      void main() { vUv = uv; vEdge = abs(normalize(normalMatrix * normal).z); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`,
    fragmentShader: `uniform float time; uniform float power; varying vec2 vUv; varying float vEdge;
      void main() {
        float ring = smoothstep(0.75, 1.0, fract(vUv.y * 3.0 - time * 0.7));
        gl_FragColor = vec4(0.24, 0.81, 0.56, power * vEdge * vEdge * (0.12 + 0.5 * pow(1.0 - vUv.y, 2.0) + ring * 0.3 * (1.0 - vUv.y)));
      }`,
  });
  return new Mesh(new CylinderGeometry(13, 7, 1, 32, 1, true), material);
}

/** A player on the way: a bright head with a tail along the path it came. */
export class Comet extends Group {
  constructor(glow, colour = "#ffc46b", tail = 26) {
    super();
    this.dots = Array.from({ length: tail }, (_, i) => {
      const share = 1 - i / tail;
      const paint = new Color(i < 2 ? "#fff6e4" : colour);
      const dot = new Sprite(new SpriteMaterial({ map: glow, color: paint, blending: AdditiveBlending, depthWrite: false, transparent: true, opacity: share ** 1.6 }));
      dot.scale.setScalar(i ? 7 * share + 1.5 : 13);
      return dot;
    });
    this.add(...this.dots);
    this.visible = false;
  }

  /** `t` from 0 to 1 along the way; the tail follows. */
  fly(from, to, bend, t) {
    this.visible = t > 0 && t < 1.25;
    if (!this.visible) return;
    this.dots.forEach((dot, i) => {
      const at = Math.min(1, t) - i * 0.012;
      dot.visible = at > 0 && at < 1 && t - i * 0.012 < 1;
      if (!dot.visible) return;
      dot.position.lerpVectors(from, to, at);
      dot.position.y += Math.sin(at * Math.PI) * bend;
    });
  }
}
