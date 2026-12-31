import { HtmlBasePlugin } from "@11ty/eleventy";
import { build } from "esbuild";

/** Where the site lives, with a slash at the end. The deploy sets it, so a custom domain needs no change here. */
const address = new URL(process.env.SITE_URL ?? "https://redstone-md.github.io/demand/");

export default function (config) {
  config.addPlugin(HtmlBasePlugin);
  config.addGlobalData("origin", address.href);
  config.addPassthroughCopy("src/assets");
  config.addPassthroughCopy({
    "../docs/assets/*.webp": "pictures",
    "../docs/assets/social.jpg": "pictures/social.jpg",
    "../docs/assets/source/shots": "pictures/shots",
    "../docs/assets/fonts": "fonts",
    "src/pictures": "pictures/story",
    "tools/models/LICENSE.txt": "assets/models-license.txt",
    "../crates/control/public/favicon.svg": "favicon.svg",
  });
  config.addWatchTarget("src/assets");
  config.addWatchTarget("src/story");
  config.on("eleventy.after", () =>
    build({
      entryPoints: { story: "src/story/main.js" },
      outdir: "_site/assets",
      bundle: true,
      splitting: true,
      format: "esm",
      minify: true,
      target: "es2022",
    }),
  );

  // "/ru/guides/" as a full address.
  config.addFilter("absolute", (path) => new URL(path.replace(/^\//, ""), address).href);
  // The same page in the other language: English lives at the root, Russian under /ru/.
  config.addFilter("inLanguage", (path, language) => (language === "ru" ? "/ru" : "") + path.replace(/^\/ru(?=\/)/, ""));
  config.addFilter("json", (value) => JSON.stringify(value).replaceAll("<", "\\u003c"));
  config.addFilter("only", (pages, language) => pages.filter((page) => page.data.language === language));
  config.addCollection("guides", (all) => all.getFilteredByTag("guide").sort((a, b) => a.data.order - b.data.order));

  return { dir: { input: "src", output: "_site" }, pathPrefix: address.pathname, markdownTemplateEngine: "njk" };
}
