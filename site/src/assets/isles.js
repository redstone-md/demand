/* The sky of the first screen: islands are servers, a click is a player who joins. */
const sky = document.getElementById("sky");
const canvas = sky.querySelector("canvas");
const paint = canvas.getContext("2d");
const still = matchMedia("(prefers-reduced-motion: reduce)");
const isles = [...sky.querySelectorAll(".isle")];
const flight = 900;
const start = 1100;
const visit = 7000;
let sparks = [];
let running = false;
let left = false;

function say(isle, state) {
  isle.dataset.state = state;
  isle.querySelector("em").textContent = sky.dataset[state].replace("%", isle.dataset.players);
}

/** A player flies in, the server starts, and sleeps again some time after. */
function join(isle) {
  if (isle.dataset.state === "waking" || isle.dataset.coming) return;
  clearTimeout(isle.sleep);
  if (isle.dataset.state === "playing") return rest(isle);
  isle.dataset.coming = "yes";
  const arrive = () => {
    delete isle.dataset.coming;
    say(isle, "waking");
    setTimeout(() => {
      say(isle, "playing");
      rest(isle);
    }, start);
  };
  if (still.matches) return arrive();
  const box = isle.getBoundingClientRect();
  const from = sky.getBoundingClientRect();
  const to = { x: box.left - from.left + box.width / 2, y: box.top - from.top + box.height * 0.4 };
  sparks.push({ to, from: { x: to.x - from.width * 0.35, y: -20 }, begun: performance.now(), arrive });
  if (!running) {
    running = true;
    requestAnimationFrame(frame);
  }
}

function rest(isle) {
  isle.sleep = setTimeout(() => say(isle, "asleep"), visit);
}

function frame(now) {
  const { width, height } = canvas;
  paint.clearRect(0, 0, width, height);
  const scale = width / sky.clientWidth;
  for (const spark of sparks) {
    for (let tail = 0; tail < 24; tail++) {
      const at = Math.min(1, (now - spark.begun) / flight) - tail * 0.014;
      if (at < 0) break;
      const x = (spark.from.x + (spark.to.x - spark.from.x) * at + Math.sin(at * Math.PI) * 60) * scale;
      const y = (spark.from.y + (spark.to.y - spark.from.y) * at ** 1.4) * scale;
      paint.globalAlpha = (1 - tail / 24) ** 2;
      paint.fillStyle = tail < 3 ? "#fff3da" : "#ffc46b";
      paint.beginPath();
      paint.arc(x, y, (5 - tail * 0.18) * scale, 0, 7);
      paint.fill();
    }
  }
  paint.globalAlpha = 1;
  const landed = sparks.filter((spark) => now - spark.begun >= flight);
  sparks = sparks.filter((spark) => !landed.includes(spark));
  for (const spark of landed) spark.arrive();
  if (sparks.length) requestAnimationFrame(frame);
  else {
    running = false;
    paint.clearRect(0, 0, width, height);
  }
}

new ResizeObserver(() => {
  const scale = Math.min(devicePixelRatio, 2);
  canvas.width = sky.clientWidth * scale;
  canvas.height = sky.clientHeight * scale;
}).observe(sky);

// Friends drop in by themselves while the sky is in view.
let next = 2;
new IntersectionObserver(([entry]) => (left = !entry.isIntersecting)).observe(sky);
const drop = () => {
  if (!left && !document.hidden) join(isles[next++ % isles.length]);
};
for (const isle of isles) isle.addEventListener("click", () => join(isle));
if (still.matches) say(isles[2], "playing");
else {
  setTimeout(drop, 700);
  setInterval(drop, 5200);
}
