import { Color, ShaderMaterial, Vector3 } from "three";

const vertexShader = `
attribute vec4 tone;
attribute vec4 light;
varying vec4 vTone;
varying vec4 vLight;
varying vec3 vPlace;
varying float vFar;
void main() {
  vTone = vec4(tone.rgb * tone.rgb, tone.a * 5.1);
  vLight = light;
  vPlace = position;
  vec4 eye = modelViewMatrix * vec4(position, 1.0);
  vFar = -eye.z;
  gl_Position = projectionMatrix * eye;
}`;

const fragmentShader = `
uniform float time;
uniform float wave;
uniform vec3 hit;
uniform vec3 night;
uniform vec2 haze;
uniform float ghost;
varying vec4 vTone;
varying vec4 vLight;
varying vec3 vPlace;
varying float vFar;

float grain(vec3 p) { return fract(sin(dot(p, vec3(12.99, 78.23, 37.72))) * 43758.55); }

void main() {
  float close = smoothstep(420.0, 120.0, vFar);
  vec3 stone = vTone.rgb * (1.0 + (grain(floor(vPlace * 4.0 + 0.013)) - 0.5) * 0.22 * close);
  float ragged = grain(floor(vPlace + 0.013)) * 7.0;
  float front = wave - distance(vPlace, hit) - ragged;
  float awake = smoothstep(0.0, 5.0, front);

  vec3 day = stone * (vec3(0.24, 0.34, 0.42) * vLight.x + vec3(1.75, 1.5, 1.2) * vLight.y + vec3(2.1, 1.15, 0.45) * vLight.z);
  float ripple = grain(floor(vPlace * vec3(1.0, 0.0, 1.0) + floor(time * 1.5) * 7.0));
  day += vLight.w * vec3(0.5, 0.75, 0.8) * step(0.93, ripple) * 0.6;
  day += vTone.rgb * vTone.a * (0.75 + 0.1 * sin(time * 2.0 + vPlace.x));

  float grey = dot(stone, vec3(0.3, 0.55, 0.15));
  vec3 asleep = (vec3(0.008, 0.016, 0.013) + grey * vec3(0.05, 0.085, 0.07)) * (vLight.x * 0.7 + vLight.y * 1.1);

  vec3 colour = mix(asleep, day, awake);
  colour += vec3(1.0, 0.62, 0.22) * exp(-abs(front - 2.0) * 0.55) * step(0.5, wave) * (0.35 + vLight.x);
  colour = mix(colour, vec3(0.02, 0.3, 0.16) * (0.3 + vLight.x * 0.7 + vLight.y * 1.2), ghost);
  colour = mix(night, colour, exp(-max(0.0, vFar - haze.x) * haze.y));
  colour = colour * (2.51 * colour + 0.03) / (colour * (2.43 * colour + 0.59) + 0.14);
  gl_FragColor = vec4(pow(clamp(colour, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
}`;

/** What everything in the scene shares. */
export const shared = {
  time: { value: 0 },
  night: { value: new Color("#0a100d").multiplyScalar(0.62) },
  haze: { value: { x: 260, y: 0.0032 } },
};

/** Blocks with their light baked in. `wave` is how far the waking has come from `hit`, in blocks. */
export function blocks() {
  return new ShaderMaterial({
    vertexShader,
    fragmentShader,
    uniforms: { ...shared, wave: { value: 0 }, hit: { value: new Vector3() }, ghost: { value: 0 } },
  });
}
