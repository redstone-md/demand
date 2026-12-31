// Renders the README's pictures from the scenes in this folder, in both languages, to `docs/assets`.
// Run from the repository's root: node docs/assets/source/render.mjs [scene…]
// Needs `playwright` with Chromium, and `ffmpeg` with libwebp, and Python with Pillow.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const scenes = process.argv.slice(2).length ? process.argv.slice(2) : ["hero", "day", "network", "panel"];
const frames = 15;
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".webp": "image/webp", ".woff2": "font/woff2" };

// Modules do not load from file://, so the repository is served for the render.
const server = createServer(async (request, response) => {
  const path = normalize(new URL(request.url, "http://localhost").pathname);
  try {
    const body = await readFile(join(process.cwd(), path));
    response.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" }).end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await chromium.launch();

for (const scene of scenes) {
  await Promise.all(["en", "ru"].map((language) => render(scene, language)));
}
if (scenes.includes("hero")) {
  const page = await browser.newPage({ viewport: { width: 1600, height: 800 }, deviceScaleFactor: 0.8 });
  await page.goto(`http://127.0.0.1:${server.address().port}/docs/assets/source/hero.html?social&at=6.4`, { waitUntil: "networkidle" });
  await page.locator("#frame").screenshot({ path: "docs/assets/social.jpg", type: "jpeg", quality: 90 });
}
await browser.close();
server.close();

async function render(scene, language) {
  const folder = mkdtempSync(join(tmpdir(), "render-"));
  try {
    await capture(scene, language, folder);
  } finally {
    rmSync(folder, { recursive: true });
  }
}

async function capture(scene, language, folder) {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, deviceScaleFactor: 1.25 });
  await page.goto(`http://127.0.0.1:${server.address().port}/docs/assets/source/${scene}.html?lang=${language}`, { waitUntil: "networkidle" });
  await page.evaluate(() => document.fonts.ready);
  const frame = page.locator("#frame");
  await frame.screenshot({ path: join(folder, "still.png"), omitBackground: true });
  execFileSync("ffmpeg", ["-y", "-loglevel", "error", "-i", join(folder, "still.png"), "-c:v", "libwebp", "-quality", "88", join("docs/assets", `${scene}-${language}.webp`)]);
  console.log(`${scene}-${language}.webp`);

  // An animation is large enough at the scene's own size.
  const loop = await page.evaluate(() => window.loop ?? 0);
  if (loop) {
    for (let index = 0; index < loop * frames; index++) {
      await page.evaluate((at) => window.draw(at), index / frames);
      await frame.screenshot({ scale: "css", path: join(folder, `${String(index).padStart(4, "0")}.png`), omitBackground: true });
    }
    const name = `${scene}-${language}-live.webp`;
    execFileSync("python3", ["docs/assets/source/live.py", folder, String(frames), join("docs/assets", name)], { stdio: "inherit" });
    console.log(name);
  }
  await page.close();
}
