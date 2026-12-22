/** Cubes of one island: they fly in, carry baked shade, and are lit by a sun, a moon and the island's own lamps. */
export const islandVertex = /* glsl */ `
attribute vec3 aCenter;
attribute vec3 aColor;
attribute vec4 aDetail;
attribute float aSun;
uniform float uTime;
uniform float uBuild;
varying vec3 vColor;
varying vec4 vDetail;
varying vec3 vNormal;
varying vec3 vLocal;
varying vec3 vView;
varying float vSun;
varying float vFlight;

float hash(vec3 p) { return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }

void main() {
  float chance = hash(aCenter);
  // Low cubes land first; each one has its own moment.
  float turn = clamp((aCenter.y + 12.0) / 22.0, 0.0, 1.0) * 0.55 + chance * 0.2;
  float landed = smoothstep(turn, turn + 0.25, uBuild);
  float flight = 1.0 - landed;
  vec3 corner = position - aCenter;
  float angle = flight * (3.0 + chance * 4.0);
  mat2 spin = mat2(cos(angle), -sin(angle), sin(angle), cos(angle));
  corner.xz = spin * corner.xz;
  corner.xy = spin * corner.xy;
  vec3 away = normalize(vec3(aCenter.x, 0.0, aCenter.z) + 0.001);
  vec3 middle = aCenter + away * flight * flight * (3.0 + chance * 7.0);
  middle.y += flight * (4.0 + chance * 9.0) + sin(uTime * 1.4 + chance * 6.28) * flight * 0.8;
  middle.xz = mix(middle.xz, mat2(cos(flight * 1.2), -sin(flight * 1.2), sin(flight * 1.2), cos(flight * 1.2)) * middle.xz, 0.9);
  vec3 point = middle + corner * mix(1.0, 0.0, smoothstep(0.55, 1.0, flight));

  float water = step(0.5, aDetail.w) * step(aDetail.w, 1.5);
  if (water > 0.5 && aCenter.y > -0.5 && position.y > 0.0) {
    point.y += -0.22 + sin(uTime * 1.3 + position.x * 0.9 + position.z * 0.7) * 0.07;
  }
  float leaves = step(2.5, aDetail.w);
  point.x += leaves * sin(uTime * 0.9 + aCenter.y * 0.5 + aCenter.z) * 0.06;

  vec4 view = modelViewMatrix * vec4(point, 1.0);
  gl_Position = projectionMatrix * view;
  vColor = aColor;
  vDetail = aDetail;
  vNormal = normal;
  vLocal = point;
  vView = (inverse(modelMatrix) * vec4(cameraPosition, 1.0)).xyz - point;
  vSun = aSun;
  vFlight = flight;
}
`;

export const islandFragment = /* glsl */ `
uniform float uTime;
uniform float uDay;
uniform float uLit;
uniform float uEmber;
uniform float uSweep;
uniform float uEnergy;
uniform float uFlash;
uniform float uHover;
uniform vec3 uSun;
uniform vec3 uLamp;
uniform vec3 uLamps[4];
uniform float uWaterGlow;
uniform vec3 uFog;
uniform vec3 uAccent;
varying vec3 vColor;
varying vec4 vDetail;
varying vec3 vNormal;
varying vec3 vLocal;
varying vec3 vView;
varying float vSun;
varying float vFlight;

float hash(vec3 p) { return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453); }
vec3 toLinear(vec3 c) { return pow(c, vec3(2.2)); }

void main() {
  vec3 normal = normalize(vNormal);
  vec3 eye = normalize(vView);
  vec3 cell = floor(vLocal - normal * 0.02 + 0.5);
  // Big pixels on each side, like a block texture.
  vec2 texel = floor(vDetail.xy * 5.0);
  float grain = hash(vec3(texel, dot(cell, vec3(1.0, 7.0, 13.0)) + dot(normal, vec3(3.0, 5.0, 9.0))));
  float tone = 0.9 + 0.1 * hash(cell);
  vec3 albedo = toLinear(vColor) * tone * mix(0.82, 1.08, grain);
  float shade = mix(0.3, 1.0, vDetail.z);
  float kind = vDetail.w;
  float water = step(0.5, kind) * step(kind, 1.5);
  float glow = step(1.5, kind) * step(kind, 2.5);

  float facing = max(dot(normal, uSun), 0.0) * vSun;
  float up = normal.y * 0.5 + 0.5;
  vec3 daySky = mix(vec3(0.17, 0.19, 0.27), vec3(0.42, 0.52, 0.66), up);
  vec3 nightSky = mix(vec3(0.012, 0.017, 0.042), vec3(0.036, 0.052, 0.115), up);
  vec3 light = mix(nightSky, daySky, uDay) * shade;
  light += mix(vec3(0.07, 0.11, 0.23), vec3(1.75, 1.42, 1.0), uDay) * facing;

  // Lamps spill warm light around them, most of all at night.
  for (int i = 0; i < 4; i++) {
    vec3 to = uLamps[i] - vLocal;
    float distance2 = dot(to, to);
    float reach = 1.0 / (1.0 + distance2 * 0.3);
    float turned = 0.45 + 0.55 * max(dot(normalize(to), normal), 0.0);
    float flicker = 0.92 + 0.08 * sin(uTime * 5.0 + float(i) * 2.4) * sin(uTime * 3.1 + float(i));
    light += toLinear(uLamp) * reach * turned * flicker * uLit * mix(1.7, 0.45, uDay) * mix(0.5, 1.0, vDetail.z);
  }

  vec3 color = albedo * light;
  float rim = pow(1.0 - max(dot(normal, eye), 0.0), 3.0);
  color += rim * mix(vec3(0.03, 0.05, 0.12), vec3(0.16, 0.17, 0.15), uDay) * shade;

  if (water > 0.5) {
    bool falling = normal.y < 0.5;
    vec2 flow = falling ? vec2(floor((vLocal.x + vLocal.z) * 5.0), floor((vLocal.y + uTime * 5.0) * 2.5)) : floor((vLocal.xz + vec2(sin(uTime * 0.4) * 0.3, -uTime * 0.7)) * 4.0);
    float foam = step(falling ? 0.86 : 0.95, hash(vec3(flow, 4.0)));
    float glint = pow(max(dot(reflect(-uSun, normalize(normal + 0.12 * vec3(sin(vLocal.x * 3.0 + uTime * 2.0), 0.0, cos(vLocal.z * 3.0 + uTime * 1.7)))), eye), 0.0), 30.0);
    color += (foam * 0.5 + glint * 0.8) * mix(vec3(0.05, 0.09, 0.17), vec3(0.85, 0.95, 1.0), uDay) * (1.0 - uWaterGlow);
    color = mix(color, toLinear(vColor) * (1.0 + foam * 1.4) * mix(0.45, 1.25, uLit), uWaterGlow);
  }
  if (glow > 0.5) {
    vec2 pane = abs(vDetail.xy - 0.5);
    float frame = smoothstep(0.5, 0.36, max(pane.x, pane.y));
    color += toLinear(vColor) * mix(0.45, 1.0, frame) * uLit * mix(1.7, 0.9, uDay);
  }

  // Embers creep over a broken island from below.
  float vein = step(0.86, hash(vec3(texel, dot(cell, vec3(3.0, 11.0, 5.0)))));
  float smoulder = 0.55 + 0.45 * sin(uTime * 1.6 + hash(cell) * 6.28);
  float deep = smoothstep(3.0, -7.0, vLocal.y);
  vec3 burnt = dot(color, vec3(0.3, 0.55, 0.15)) * vec3(1.1, 0.34, 0.26);
  color = mix(color, burnt, uEmber * 0.86);
  color += vec3(1.5, 0.2, 0.05) * vein * smoulder * (0.12 + deep) * uEmber;

  // A band of energy that runs up the island and holds loose cubes together.
  float height = vLocal.y + 0.5 * sin(vLocal.x * 0.8 + uTime * 2.0);
  float band = exp(-pow((height - mix(-13.0, 12.0, uSweep)) * 0.6, 2.0));
  vec2 border = abs(vDetail.xy - 0.5);
  float wire = smoothstep(0.4, 0.5, max(border.x, border.y));
  color += uAccent * uEnergy * (band * (0.5 + wire * 2.2) + smoothstep(0.02, 0.5, vFlight) * (0.22 + wire * 1.5));
  color += uAccent * uFlash * (0.25 + rim * 2.0 + wire * 0.4);
  color *= 1.0 + uHover * 0.22;

  // The rock below melts into the page.
  color = mix(color, uFog, smoothstep(-2.5, -10.5, vLocal.y) * 0.97);
  color = color / (1.0 + max(color - 0.75, 0.0) * 0.5);
  gl_FragColor = vec4(pow(max(color, 0.0), vec3(1.0 / 2.2)), 1.0);
}
`;
