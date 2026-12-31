// Takes the pictures for visitors without the moving story: `node tools/stills.mjs http://localhost:8080/demand/`.
// Needs Playwright with Chromium. `npm run dev` serves the address.
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";

const { chromium } = createRequire(import.meta.url)("playwright");
const address = process.argv[2] ?? "http://localhost:8080/demand/";
const folder = new URL("../src/pictures/", import.meta.url);
const moments = { sky: 0, join: 0.38, machine: 0.5, backup: 0.79, games: 1 };
const windows = { "": { width: 1600, height: 900 }, "-small": { width: 780, height: 1400 } };

mkdirSync(folder, { recursive: true });
const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const page = await browser.newPage();
for (const [suffix, viewport] of Object.entries(windows)) {
  await page.setViewportSize(viewport);
  for (const [name, at] of Object.entries(moments)) {
    await page.goto(`${address}?at=${at}`);
    await page.waitForSelector("html[data-posed]", { state: "attached" });
    await page.waitForTimeout(500);
    const picture = (await page.screenshot()).toString("base64");
    const webp = await page.evaluate(async (source) => {
      const image = new Image();
      image.src = `data:image/png;base64,${source}`;
      await image.decode();
      const canvas = Object.assign(document.createElement("canvas"), { width: image.width, height: image.height });
      canvas.getContext("2d").drawImage(image, 0, 0);
      return canvas.toDataURL("image/webp", 0.82).split(",")[1];
    }, picture);
    writeFileSync(new URL(`${name}${suffix}.webp`, folder), Buffer.from(webp, "base64"));
  }
}
for (const name of ["fjord", "snow", "desert", "mine", "deep", "home", "cloud", "vault"]) {
  await page.goto(`${address}?at=${name}`);
  await page.waitForSelector("html[data-portrait]", { state: "attached" });
  const picture = await page.evaluate(() => document.documentElement.dataset.portrait.split(",")[1]);
  writeFileSync(new URL(`${name}.webp`, folder), Buffer.from(picture, "base64"));
}
await browser.close();
