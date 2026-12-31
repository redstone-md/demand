# Sources of the README's pictures

Each `.html` file is a scene, 1600 pixels wide, with its texts in English and Russian. `render.mjs` turns them into the
WebP files one folder up:

```bash
node docs/assets/source/render.mjs          # all of them
node docs/assets/source/render.mjs hero day # some of them
```

It needs Playwright with Chromium, `ffmpeg` with libwebp, and Python with Pillow. `hero.html` moves: `window.loop` is its
length in seconds and `window.draw(at)` draws a moment of it. `live.py` joins the frames. The same scene
makes `social.jpg`, which links to the site show.

`shots/` holds pictures of a real panel with demo names. The isles come from the launcher's art in
`crates/control/public/launcher`, the fonts in `../fonts` are under the SIL Open Font License.
