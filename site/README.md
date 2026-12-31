# The site

<https://redstone-md.github.io/demand/>, built with [Eleventy](https://www.11ty.dev) from this folder.

```bash
cd site
npm install
npm run dev     # http://localhost:8080/demand/
npm run build   # into _site
```

| Path | What it holds |
|---|---|
| `texts/` | the words of the first page, English and Russian |
| `src/en`, `src/ru` | the pages; `guides/*.md` are the articles |
| `src/_includes` | layouts |
| `src/_data/games.js` | the list of games, read from `crates/control/eggs` at every build |
| `src/story` | the 3D story of the first page: `main.js` follows the scroll, `world.js` says what happens when, `rig.js` moves the camera |
| `src/pictures` | the story as still pictures, for visitors without motion, and single models |
| `src/assets` | styles, small scripts and `models.bin` |
| `tools/models` | what builds the isles and machines out of blocks |

Every page exists in both languages under the same name, so the links between them (`hreflang`) and the sitemap come by
themselves. Screenshots and fonts are copied from `docs/assets`.

## The story

The light of every model is worked out in the browser when it loads, so a frame costs little: there are no shadow maps
and no post-processing. A slow computer gets a softer picture. Without WebGL 2, with reduced motion or with data saving
on, the page shows still pictures instead.

```bash
python3 tools/models/export.py      # after a change to a model; needs numpy
node tools/stills.mjs               # after a change to the scene, while `npm run dev` runs; needs Playwright
```

`?at=0.5` stops the story at one moment, `?at=vault` shows one model alone.

## Guides

A new guide is one Markdown file in each language with `art` (a model from `src/pictures`), `order`, `title`, `heading` and `description`. Set `updated` when
you change what a guide says.

## Publishing

The `site` job of `ci.yml` publishes it from `main` when GitHub Pages is on: Settings → Pages → Source: GitHub Actions.
A custom domain set there is picked up by the next run. The job then tells Bing, Yandex and others through IndexNow.
