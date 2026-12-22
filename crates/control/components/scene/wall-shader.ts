/** Bends a flat 2:3 card onto the inside of a cylinder around the viewer. */
export const wallVertex = /* glsl */ `#version 300 es
in vec2 aSpot;
uniform float uAngle;
uniform float uWake;
uniform float uFlip;
uniform float uAspect;
uniform float uFocal;
uniform vec2 uLean;
out vec2 vSpot;

const float HALF = 0.218;
const float HEIGHT = 0.654;
const float BACK = 0.8;
const float FLOOR = -0.365;

void main() {
  vSpot = aSpot;
  float angle = uAngle + (aSpot.x * 2.0 - 1.0) * HALF;
  float radius = 1.0 - uWake * 0.07;
  float y = (aSpot.y - 0.5) * HEIGHT;
  // The floor mirrors the card.
  y = mix(y, 2.0 * FLOOR - y, uFlip);
  float depth = radius * cos(angle) + BACK;
  float x = radius * sin(angle) + uLean.x * 0.03;
  y += 0.055 + uLean.y * 0.02 * depth;
  gl_Position = vec4(x * uFocal / uAspect, y * uFocal, 0.0, max(depth, 0.001));
}
`;

/** A card sleeps at the sides, dark and cold, and lights up from one corner on its way to the middle. */
export const wallFragment = /* glsl */ `#version 300 es
precision highp float;
uniform sampler2D uPicture;
uniform vec3 uAccent;
uniform float uWake;
uniform float uFlip;
uniform float uShown;
uniform float uAngle;
uniform float uTime;
in vec2 vSpot;
out vec4 oColor;

const vec2 CARD = vec2(2.0, 3.0);

float edge(vec2 spot) {
  vec2 away = abs((spot - 0.5) * CARD) - CARD * 0.5 + 0.13;
  return length(max(away, 0.0)) + min(max(away.x, away.y), 0.0) - 0.13;
}

void main() {
  float off = edge(vSpot);
  float soft = max(fwidth(off), 0.0005);
  float cover = 1.0 - smoothstep(-soft, soft, off);
  vec3 picture = texture(uPicture, vSpot).rgb;

  float grey = dot(picture, vec3(0.3, 0.59, 0.11));
  float breath = 0.5 + 0.5 * sin(uTime * 0.9 + uAngle * 5.0);
  vec3 asleep = mix(vec3(grey), picture, 0.35) * vec3(0.20, 0.27, 0.36) * (0.85 + 0.25 * breath);

  // The light runs over the card with a wavy front.
  float way = vSpot.x * 0.35 + vSpot.y * 0.65 + 0.035 * sin(vSpot.x * 9.0 + uTime * 1.4) + 0.02 * sin(vSpot.x * 23.0 - uTime);
  float front = uWake * 1.5 - 0.2 - way;
  float lit = smoothstep(-0.02, 0.06, front);
  vec3 color = mix(asleep, picture, lit);
  float glow = exp(-abs(front) * 16.0) * step(0.001, uWake) * (1.0 - uWake * uWake);
  color += uAccent * glow * 0.9;

  // A slow gleam and a rim, as on glass.
  float gleam = smoothstep(0.16, 0.0, abs(vSpot.x + vSpot.y * 0.35 - 0.2 - uAngle * 1.6));
  color += gleam * 0.09 * (0.4 + uWake);
  float rim = smoothstep(-0.03, -0.004, off);
  color += rim * mix(vec3(0.16, 0.2, 0.24), uAccent * 0.55 + 0.15, uWake);

  float alpha = cover * uShown;
  if (uFlip > 0.5) alpha *= 0.24 * smoothstep(0.5, 0.0, vSpot.y);
  oColor = vec4(color * alpha, alpha);
}
`;
