/** The story of the first page: the scroll tells it, and the 3D is loaded after the page itself. */
const section = document.getElementById("story");
const captions = [...section.querySelectorAll("[data-from]")].map((element) => ({
  element,
  from: Number(element.dataset.from),
  to: Number(element.dataset.to),
}));
const chips = [...section.querySelectorAll(".chip")];
const still = new URLSearchParams(location.search).get("at");
const FADE = 0.035;
const clamp = (value) => Math.min(1, Math.max(0, value));

let world;
let target = 0;
let shown = 0;
let last = 0;
let frame = 0;
let slow = 0;
let ratio = Math.min(devicePixelRatio, 1.75);
const look = { x: 0, y: 0 };

function measure() {
  const { top, height } = section.getBoundingClientRect();
  target = clamp(-top / Math.max(1, height - innerHeight));
  play();
}

function play() {
  if (!frame && world && !document.hidden && section.getBoundingClientRect().bottom > 0) frame = requestAnimationFrame(tick);
}

function tick(now) {
  frame = 0;
  const seconds = last ? Math.min(0.05, (now - last) / 1000) : 0.016;
  keepPace(now - last);
  last = now;
  shown += (target - shown) * (1 - Math.exp(-seconds * 7));
  if (Math.abs(target - shown) < 0.0002) shown = target;
  world.draw(shown, seconds, look);
  caption(shown);
  names(shown);
  play();
  if (!frame) last = 0;
}

/** A slow machine gets a softer picture. */
function keepPace(took) {
  slow = took > 24 && took < 400 ? slow + 1 : Math.max(0, slow - 0.5);
  if (slow < 20 || ratio <= 0.7) return;
  slow = 0;
  ratio *= 0.8;
  world.resize(innerWidth, section.firstElementChild.clientHeight, ratio);
}

function caption(progress) {
  for (const { element, from, to } of captions) {
    const coming = from <= 0 ? 1 : clamp((progress - from) / FADE);
    const staying = to >= 1 ? 1 : clamp((to - progress) / FADE);
    const seen = Math.min(coming, staying);
    element.style.opacity = seen;
    element.style.visibility = seen > 0.02 ? "visible" : "hidden";
    element.style.transform = seen === 1 ? "none" : `translateY(${(1 - seen) * (staying < 1 ? -22 : 22)}px)`;
  }
}

/** The names under the isles, with what each server does. */
function names(progress) {
  for (const chip of chips) {
    const { isle } = chip;
    const place = world.label(isle);
    const told = isle === world.hero && isle.told;
    const seen = told
      ? 1
      : chip.dataset.front !== undefined
        ? Math.max(1 - clamp((progress - 0.08) / 0.05), clamp((progress - 0.92) / 0.05))
        : clamp((progress - 0.92) / 0.05);
    chip.style.opacity = seen;
    chip.style.visibility = seen > 0.02 ? "visible" : "hidden";
    chip.style.left = `${place.x * 100}%`;
    chip.style.top = `${place.y * 100}%`;
    const state = told || (isle.awake > 0.75 ? "playing" : isle.lit ? "waking" : "asleep");
    if (chip.dataset.state === state) continue;
    chip.dataset.state = state;
    chip.querySelector("em").textContent = section.dataset[state].replace("%", chip.dataset.players);
  }
}

/** Friends drop in by themselves while the first screen is in view. */
function drop() {
  if (shown > 0.1 || document.hidden) return;
  const asleep = world.isles.filter((isle) => !isle.lit && isle !== world.hero && chips.some((chip) => chip.isle === isle && chip.dataset.front !== undefined));
  if (asleep.length) world.join(asleep[Math.floor(Math.random() * asleep.length)]);
}

async function open() {
  const canvas = section.querySelector("canvas");
  const { World } = await import("./world.js");
  const players = Object.fromEntries(chips.map((chip) => [chip.dataset.isle, Number(chip.dataset.players)]));
  world = await World.open(canvas, new URL("models.bin", import.meta.url), players);
  for (const chip of chips) {
    chip.isle = world.isles.find(({ name }) => name === chip.dataset.isle);
    chip.addEventListener("click", () => world.join(chip.isle));
  }
  const resize = () => {
    world.resize(canvas.clientWidth, canvas.clientHeight, ratio);
    measure();
  };
  if (still in world || world.isles.some(({ name }) => name === still)) return portrait();
  if (still !== null) return pose(Number(still), resize);
  resize();
  shown = target;
  new ResizeObserver(resize).observe(canvas);
  addEventListener("scroll", measure, { passive: true });
  document.addEventListener("visibilitychange", play);
  canvas.addEventListener("webglcontextlost", giveUp);
  if (matchMedia("(hover: hover)").matches) {
    addEventListener("pointermove", ({ clientX, clientY }) => {
      look.x = (clientX / innerWidth) * 2 - 1;
      look.y = (clientY / innerHeight) * 2 - 1;
    }, { passive: true });
  }
  canvas.addEventListener("click", ({ clientX, clientY }) => {
    const near = world.isles
      .map((isle) => ({ isle, place: world.label(isle) }))
      .map(({ isle, place }) => ({ isle, far: Math.hypot(place.x * innerWidth - clientX, place.y * innerHeight - 90 - clientY) }))
      .sort((a, b) => a.far - b.far)[0];
    if (near.far < 190 && near.isle !== world.hero) world.join(near.isle);
  });
  const first = world.isles[0];
  first.awake = first.goal = 1;
  first.until = 14;
  document.documentElement.dataset.drawn = "";
  setTimeout(drop, 900);
  setInterval(drop, 3800);
}

/** `?at=vault`: one model alone, for the pictures of the page. */
function portrait() {
  world.resize(480, 480, 1);
  world.portrait(still);
  document.documentElement.dataset.portrait = world.renderer.domElement.toDataURL("image/webp", 0.86);
}

/** `?at=0.5`: one moment without words, for the still pictures. */
function pose(progress, resize) {
  resize();
  cancelAnimationFrame(frame);
  if (progress < 0.1) for (const isle of world.isles.slice(0, 3)) if (isle !== world.hero) isle.awake = isle.goal = 1;
  for (const isle of world.isles) isle.until = 99;
  for (let i = 0; i < 60; i++) world.move(progress, 0.05, look);
  world.draw(progress, 0, look);
  document.documentElement.dataset.drawn = "";
  document.documentElement.dataset.posed = "";
}

function giveUp() {
  cancelAnimationFrame(frame);
  world = undefined;
  delete document.documentElement.dataset.story;
  delete document.documentElement.dataset.drawn;
  for (const { element } of captions) element.removeAttribute("style");
}

if (document.documentElement.dataset.story) {
  caption(0);
  open().catch((reason) => {
    console.warn(reason);
    giveUp();
  });
}
