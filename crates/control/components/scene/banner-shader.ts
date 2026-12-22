export const bannerVertex = /* glsl */ `
attribute vec2 aPlace;
varying vec2 vUv;
void main() {
  vUv = aPlace * 0.5 + 0.5;
  gl_Position = vec4(aPlace, 0.0, 1.0);
}
`;

/** A still picture brought to life: depth from its brightness and height, and the weather of the server's state. */
export const bannerFragment = /* glsl */ `
precision highp float;
varying vec2 vUv;
uniform sampler2D uPicture;
uniform vec2 uSize;
uniform vec2 uPictureSize;
uniform vec2 uAnchor;
uniform vec2 uDrift;
uniform float uTime;
uniform float uNight;
uniform float uBusy;
uniform float uFailed;
uniform float uLive;
uniform float uBurst;
uniform float uSweep;
uniform vec3 uAccent;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float clouds(vec2 p) { return noise(p) * 0.55 + noise(p * 2.1 + 3.0) * 0.3 + noise(p * 4.3 + 8.0) * 0.15; }
float brightness(vec3 c) { return dot(c, vec3(0.3, 0.59, 0.11)); }

/** The part of the picture that object-fit: cover shows. */
vec2 cover(vec2 uv) {
  float frame = uSize.x / uSize.y;
  float picture = uPictureSize.x / uPictureSize.y;
  vec2 share = frame > picture ? vec2(1.0, picture / frame) : vec2(frame / picture, 1.0);
  share *= 0.96;
  return uv * share + (1.0 - share) * vec2(uAnchor.x, 1.0 - uAnchor.y);
}

/** Squares of light that rise; each cell of the grid holds one at a time. */
float motes(vec2 pixel, float cell, float speed, float share) {
  vec2 grid = pixel / cell;
  grid.y -= uTime * speed;
  grid.x += sin(uTime * 0.5 + floor(grid.y) * 2.0) * 0.25;
  vec2 id = floor(grid);
  vec2 spot = fract(grid) - 0.5 - (vec2(hash(id), hash(id + 5.0)) - 0.5) * 0.7;
  float size = 0.018 + 0.03 * hash(id + 2.0);
  float square = step(max(abs(spot.x), abs(spot.y)), size);
  return square * step(1.0 - share, hash(id + 9.0)) * (0.55 + 0.45 * sin(uTime * 2.0 + hash(id) * 6.28));
}

void main() {
  vec2 pixel = vUv * uSize;
  vec2 uv = vUv;

  // Blocks in front of the sweep are still loose; behind it the picture is whole.
  float block = 18.0;
  vec2 cube = floor(pixel / block);
  float chance = hash(cube);
  float line = vUv.x + (vUv.y - 0.5) * 0.35 + (chance - 0.5) * 0.14;
  float front = mix(-0.35, 1.45, uSweep);
  float ahead = smoothstep(front - 0.02, front + 0.16, line) * uBusy;
  vec2 inside = fract(pixel / block) - 0.5;
  uv = mix(uv, (cube + 0.5 + inside * 0.25) * block / uSize, step(0.35, ahead));
  uv.y += ahead * chance * 0.05;

  vec2 place = cover(uv);
  float near = 1.0 - smoothstep(0.1, 0.85, vUv.y);
  float relief = brightness(texture2D(uPicture, place).rgb);
  vec2 shift = uDrift * vec2(0.014, 0.01) * (near * 1.3 + relief * 0.35 - 0.45);
  vec3 picture = texture2D(uPicture, clamp(place + shift, 0.002, 0.998)).rgb;
  float value = brightness(picture);
  float high = smoothstep(0.35, 0.95, vUv.y);

  vec3 day = picture * (1.0 + 0.1 * uLive);
  float ray = smoothstep(0.45, 0.8, clouds(vec2((vUv.x + vUv.y * 0.55) * 3.2 - uTime * 0.05, uTime * 0.04)));
  day += vec3(1.0, 0.9, 0.66) * ray * (0.05 + 0.13 * high) * uLive;

  // Night: cold and dark, though the brightest spots, lamps and lava, keep some of their warmth.
  float lamp = smoothstep(0.62, 0.95, picture.r) * smoothstep(0.12, 0.5, picture.r - picture.b);
  vec3 night = mix(vec3(value), picture, 0.5) * vec3(0.19, 0.27, 0.4) * mix(1.1, 0.7, high);
  night += picture * lamp * vec3(0.55, 0.38, 0.2);
  vec2 sky = floor(pixel / 3.0);
  float star = step(0.994, hash(sky)) * high * (0.5 + 0.5 * sin(uTime * 1.6 + hash(sky + 4.0) * 6.28));
  night += vec3(0.8, 0.88, 1.0) * star * 1.1;
  float mist = clouds(vec2(vUv.x * uSize.x / uSize.y * 0.9 - uTime * 0.045 - uDrift.x * 0.1, vUv.y * 3.0 + uTime * 0.02));
  night += vec3(0.2, 0.27, 0.4) * smoothstep(0.42, 0.85, mist) * (0.25 + near * 0.55);
  vec3 color = mix(day, night, uNight);

  // Energy.
  vec2 edge = abs(inside);
  float wire = smoothstep(0.4, 0.49, max(edge.x, edge.y));
  float band = exp(-pow((line - front) * 9.0, 2.0)) * uBusy;
  color = mix(color, vec3(value) * mix(vec3(0.35), uAccent, 0.35) * 0.65, ahead * 0.85);
  color += uAccent * (wire * ahead * step(0.55, chance) * 0.3 + band * (0.28 + wire * 0.9));

  // Embers.
  vec3 burnt = mix(vec3(value) * vec3(0.62, 0.3, 0.25), picture * vec3(0.55, 0.34, 0.3), 0.45);
  float heat = clouds(vec2(vUv.x * 7.0, vUv.y * 3.0 - uTime * 0.12)) * near;
  color = mix(color, burnt + vec3(0.75, 0.17, 0.05) * smoothstep(0.35, 0.8, heat) * 0.55, uFailed);

  float light = motes(pixel, 64.0, 0.16, 0.45) + motes(pixel + 31.0, 40.0, 0.24, 0.2);
  vec3 spark = mix(mix(vec3(1.0, 0.92, 0.7), uAccent, step(0.5, hash(floor(pixel / 64.0).xx))), vec3(1.0, 0.42, 0.16), uFailed);
  color += spark * light * (uLive * 0.75 + uFailed * 0.9 + uBurst + uBusy * 0.5);

  // The moment a server wakes: a ring of light from the middle.
  float ring = length((vUv - 0.5) * vec2(uSize.x / uSize.y, 1.0));
  float wave = exp(-pow((ring - (1.0 - uBurst) * uSize.x / uSize.y * 0.75) * 5.0, 2.0));
  color += (uAccent * wave * 0.8 + vec3(0.22)) * uBurst;
  gl_FragColor = vec4(color, 1.0);
}
`;
