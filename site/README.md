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
| `src/assets` | styles and scripts |

Every page exists in both languages under the same name, so the links between them (`hreflang`) and the sitemap come by
themselves. Pictures, fonts and isles are copied from `docs/assets` and the launcher.

A new guide is one Markdown file in each language with `order`, `title`, `heading` and `description`. Set `updated` when
you change what a guide says.

The `site` job of `ci.yml` publishes it from `main` when GitHub Pages is on: Settings → Pages → Source: GitHub Actions.
A custom domain set there is picked up by the next run. The job then tells Bing, Yandex and others through IndexNow.
