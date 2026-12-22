/** The sky behind the islands. It is see-through at its edges, so the page shows and no box is drawn. */
export const skyVertex = /* glsl */ `
varying vec2 vPlace;
void main() {
  vPlace = position.xy;
  gl_Position = vec4(position.xy, 1.0, 1.0);
}
`;

export const skyFragment = /* glsl */ `
uniform float uTime;
uniform float uAspect;
uniform float uDay;
uniform vec2 uDrift;
uniform vec3 uAccent;
varying vec2 vPlace;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float clouds(vec2 p) {
  float sum = 0.0;
  float weight = 0.5;
  for (int i = 0; i < 4; i++) {
    sum += noise(p) * weight;
    p = p * 2.03 + 7.1;
    weight *= 0.5;
  }
  return sum;
}

void main() {
  vec2 place = vec2(vPlace.x * uAspect, vPlace.y);
  vec2 far = place + uDrift * 0.06;
  float curtain = clouds(vec2(far.x * 1.1 + uTime * 0.03, far.y * 0.5 - uTime * 0.02));
  float fold = exp(-pow((far.y - 0.2 - (curtain - 0.45) * 1.7) * 1.9, 2.0));
  vec3 color = mix(uAccent * 0.34, vec3(0.1, 0.24, 0.42), curtain) * fold * mix(0.55, 0.9, uDay);
  float mist = clouds(vec2(place.x * 1.3 - uTime * 0.05, place.y * 2.4 + uTime * 0.02) + uDrift * 0.12);
  color += vec3(0.14, 0.19, 0.24) * smoothstep(0.42, 0.85, mist) * smoothstep(0.5, -0.8, place.y) * 0.8;

  vec2 field = (place + uDrift * 0.03) * 26.0;
  vec2 cell = floor(field);
  float star = step(0.965, hash(cell));
  vec2 spot = fract(field) - 0.5;
  float square = step(max(abs(spot.x), abs(spot.y)), 0.05 + 0.05 * hash(cell + 3.0));
  color += vec3(0.75, 0.85, 1.0) * star * square * (0.35 + 0.35 * sin(uTime * 1.5 + hash(cell + 9.0) * 6.28));

  float edge = smoothstep(1.0, 0.45, abs(vPlace.x)) * smoothstep(1.0, 0.4, abs(vPlace.y));
  color *= edge;
  float alpha = clamp(max(color.r, max(color.g, color.b)), 0.0, 1.0);
  gl_FragColor = vec4(color, alpha);
}
`;

/** Square puffs of smoke over a chimney and motes of light around the land; both live in one buffer. */
export const airVertex = /* glsl */ `
attribute vec4 aSeed;
uniform float uTime;
uniform float uScale;
uniform float uLife;
uniform float uEnergy;
uniform float uEmber;
uniform vec3 uChimney;
varying float vAlpha;
varying float vSmoke;
varying float vWarm;

void main() {
  vSmoke = step(aSeed.w, 0.3);
  float age = fract(uTime * mix(0.045, 0.13, vSmoke) * (0.7 + aSeed.x * 0.6) + aSeed.y);
  vec3 smoke = uChimney + vec3(age * age * 3.4 + sin(age * 7.0 + aSeed.x * 6.28) * 0.4 * age, age * 5.6, -age * 1.2 + (aSeed.z - 0.5) * age);
  float turn = aSeed.x * 6.283 + uTime * (0.06 + uEnergy * 0.5);
  float reach = 5.0 + aSeed.z * 7.0;
  vec3 mote = vec3(cos(turn) * reach, mix(-7.0, 9.0, age) + sin(uTime + aSeed.z * 9.0) * 0.4, sin(turn) * reach);
  vec4 view = modelViewMatrix * vec4(mix(mote, smoke, vSmoke), 1.0);
  gl_Position = projectionMatrix * view;
  float size = mix(0.16 + aSeed.z * 0.14, 0.4 + age * 1.1, vSmoke);
  gl_PointSize = max(1.0, size * uScale / -view.z);
  float fade = smoothstep(0.0, 0.15, age) * smoothstep(1.0, 0.5, age);
  vAlpha = fade * mix(max(max(uLife * 0.75, uEnergy), uEmber * 0.9), uLife * 0.34, vSmoke);
  vWarm = aSeed.z;
}
`;

export const airFragment = /* glsl */ `
uniform vec3 uAccent;
uniform vec3 uLamp;
uniform float uEnergy;
uniform float uEmber;
varying float vAlpha;
varying float vSmoke;
varying float vWarm;

void main() {
  vec3 mote = mix(mix(uLamp, uAccent * 1.6, clamp(uEnergy + step(0.7, vWarm) * 0.5, 0.0, 1.0)), vec3(1.0, 0.36, 0.14), uEmber);
  vec3 color = mix(mote, vec3(0.82, 0.86, 0.9), vSmoke);
  // Premultiplied: motes add light, smoke covers.
  gl_FragColor = vec4(color * vAlpha, vAlpha * mix(0.15, 1.0, vSmoke));
}
`;
