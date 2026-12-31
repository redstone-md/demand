# Frontend

The control plane UI lives in `crates/control`: React pages rendered by volt.rs,
Tailwind CSS v4 and shadcn/ui.

## Theme and fonts

- Colours, radius and shadows come from the tweakcn `supabase` preset in
  `app/globals.css`. Components use tokens (`bg-primary`, `text-muted-foreground`),
  never literal colours. `text-link` (`--link`) is the green used for text links
  on dark surfaces, where `--primary` is too dark to read. `text-danger`
  (`--danger`) is the red for error text: the dark `--destructive` is a
  background colour and too dark for text.
- The preset names Outfit, which has no Cyrillic. The root layout loads Onest and
  JetBrains Mono with `latin` and `cyrillic` subsets into `--font-theme-sans` and
  `--font-theme-mono`, and the tokens point at them.
- The app renders dark only (`class="dark"` on `<html>`).

## Languages

English and Russian. `volt.toml` sets `[i18n] locales = ["en", "ru"]`: English is
served without a prefix, Russian under `/ru`. The language menu in the headers
switches the prefix, and volt keeps the choice in the `VOLT_LOCALE` cookie.

Strings live in `lib/i18n/messages/en.ts` and `ru.ts`, read with `useTranslations`
from [`use-intl`](https://next-intl.dev/docs/environments/core-library).
`Messages` is the type of the English object, so a missing or extra Russian key
fails the type check. Dates render in UTC to keep server and browser output equal.

Every page is translated, the sign-in, settings, admin and error pages included.
Rust actions and loaders answer in English; `errors.server` in the catalogue lists
the messages users see, each equal to its Rust string with `{name}` for the filled-in
parts, and `useServerText` (`lib/i18n/server-text`) shows them in the page's language.
`ActionForm`, `FormField`, `ServerError` and the error page use it; a message not listed
is shown as Rust sent it, so a new Rust message needs its line there. OAuth sign-in and
linking pass `?locale=`, so the callback opens the next page in the same language.
Emails (confirmation, password reset, invite) are written in the language of the page
that sent them (`server/mail/templates.rs`), and their links open that language.
Page titles in `<title>` stay English: `generateMetadata` gets no locale in volt.

## Layout

Rules that keep every page on one grid:

- A signed-in page starts with `Page` (`components/app/page.tsx`): the shell's full
  width, the standard header and one gap between blocks. Pages set no width of their own.
- The shell's content is a container. Blocks inside use container breakpoints (`@xl:`,
  `@4xl:`), not viewport ones (`sm:`, `lg:`), because the sidebar takes 256 px of the
  window. `BentoTile` and the fields side of `FormSection` are containers too. Dialogs
  render outside the shell, so they keep viewport breakpoints.
- Names, hosts and paths can be one long word. `app/globals.css` wraps text anywhere and
  caps implicit grid columns; rows that must stay on one line use `min-w-0` and `truncate`.
- Only tables, catalogues and logs scroll. `Page fill` gives a page the window's height
  on a window with room (the `tall` variant: 48 rem wide, 35 rem high). On a phone
  nothing fills the window: pages are one column and the document scrolls. A scroller
  inside a locked frame breaks there, because iOS moves the frame when the keyboard opens. A new thing with many
  fields is a `StepForm` (`components/forms/step-form.tsx`): at most six fields a step,
  steps slide sideways, nothing is sent before the last one. An existing thing with many
  settings is `SettingsPanes` (`components/app/settings-panes.tsx`): a list of sections
  with one open, also reachable as `#section`. Closed sections stay mounted, and
  `ActionForm` with `only` splits one form over several of them. An old name of a
  section goes into `also` of the one that took it in, so links keep working.
- A settings section is a grid of cards, all with the same head: `SettingCard`
  (`components/app/setting-card.tsx`), or `ActionForm` with `card`, whose button is the
  card's last line. A list in a card is `SettingRows` (`setting-row.tsx`), and what
  changes one entry opens in a dialog. Fields few people need go into the form's `more`.
- A row of buttons is `flex flex-wrap`; a button's label wraps instead of leaving its card.

| Area | Files | Source |
|---|---|---|
| App shell | `components/app/app-shell.tsx`, `app-sidebar.tsx`, `sidebar-capacity.tsx`, `app-breadcrumbs.tsx` | adapted from `@shadcnstore/app-1` over the shadcn `sidebar`; the active link is a brand-coloured pill, a Machines shortcut sits above the user. The top bar is opaque with a bottom rule, as tall as the sidebar's logo row, and shows the page as breadcrumbs (shadcn `breadcrumb`, Origin UI layout): the sidebar section with its icon, then the pages below it from `crumbs` in the catalogue; phones show only the last crumb, with a way back. An item is called by its name, and the tabs of a server count as one page |
| Setup | `app/setup`, `app/tour`, `app/welcome`, `components/setup/*` | full screen, outside the app shell; `Frame` holds one idea a page: words and controls beside a `LiveBanner` whose picture shows what they change; `Story` tells how Demand works in five beats; unsent fields stay in `useDraft`; texts in `lib/i18n/messages/setup/`; see [setup.md](domains/setup.md) |
| Overview | `app/(app)/dashboard/page.tsx`, `components/dashboard/*`, `components/app/bento-tile.tsx` | variant 09 "Bento" of the console design canvas; the loader in `server/overview` sums up servers, players, machines, backups and 30-day cloud spend, a new account sees three set-up steps with done marks, and whoever set the instance up a `ChecklistTile` |
| Navigation | `lib/nav.ts` | groups by domain; labels are catalogue keys |
| Room and limits | `components/room/*`, `app/(app)/machines/limits/**` | `RoomBar` shows who holds a machine's memory: solid for servers with players, pale for empty ones, moving for those on their way, grey for the system and servers not shared with the viewer. `RoomStrip` is on the server list, `RoomTile` on a machine's page. `useStartHint` says beside every Start button whom it puts to sleep. `/libraries…` redirects (`volt.toml`). `DeleteForm` (`components/forms`) is the danger-zone button of servers and limits |
| Moves | `components/servers/safety-settings.tsx`, `components/servers/overview/safety-notice.tsx`, `components/machines/entrance*.tsx` | the Spare copy card, the questions about a machine that is off or came back, the entrance switch; texts in `lib/i18n/messages/servers/safety.*` and `entrance.*`; see [moves.md](domains/moves.md) |
| Storage | `app/(app)/storage`, `servers/[id]/backups` | targets as Bento cards; Backups tab polls jobs |
| Notifications | `app/(app)/notifications`, `components/notifications/*` | `SettingsPanes`: channels as cards, and one pane per messenger to connect it; `ChatSetup` asks every 3 s for the chat of a new Telegram bot; texts in `lib/i18n/messages/notifications/` |
| Server pages | `app/(app)/servers/**`, `components/servers/*`, `components/games/game-art.tsx` | texts in `lib/i18n/messages/servers/`; header with game banner and icon, route-based tabs; the overview (`components/servers/overview/*`) is one window: a notice for what needs attention (`notice.tsx`, a crash in `crash-notice.tsx` with its log in `crash-dialog.tsx`), address, console tail, players and facts; settings are `SettingsPanes` over one `ActionForm` whose `groups` are `FormSection`s; a new server is a `StepForm` with a live `ServerPreview` beside it; `RunBadge` and `PowerButtons` (one small `Form` per action) sit in the header of every tab, and `ServerFrame` (`components/servers/frame/*`, mounted by `servers/[id]/layout.tsx`) reloads the open tab through `useAutoRefresh`, faster while a phase is changing |
| Server console | `components/servers/console/*` | log panel and side rail; header layout (search, level chips, line count) after 21st.dev's Log Viewer by klyv-ui; console tokens `--console`, `--console-foreground`, `--info`, `--warning`, `--event` in `app/globals.css`; `npm test` runs the line parser test with Node's test runner |
| Properties editor | `app/(app)/servers/[id]/properties`, `components/servers/properties/*` | sections in `SettingsPanes`; field kinds, sections and defaults in `schema.ts`, the draft and diff as pure functions in `draft.ts`, shared through `editor-context.tsx`; `controls/` has the setting controls and the pictures drawn as SVG, `motd/` the message as runs of styled text (`motd.ts`) in a `contentEditable` line that the browser edits and the runs are read back from, `icon/` the cutter, `presets/` the styles. Minecraft's 16 colours are inline styles and the Handjet font is used in the preview alone, since both are game data rather than theme; texts in `lib/i18n/messages/properties/` |
| Players tab | `app/(app)/servers/[id]/players`, `components/servers/players/*` | texts in `lib/i18n/messages/servers/players.*.ts`; the count comes with the loader and its auto refresh, the lists from an action, and changes answer in the toasts of the plugins tab. `PlayerHead` draws a head from one picture: two layers when flat, a CSS cube when it turns; a row becomes a cube only under the pointer. `MinecraftPlayers` tells it whether names have skins |
| Plugins tab | `app/(app)/servers/[id]/plugins`, `components/servers/plugins/*` | texts in `lib/i18n/messages/plugins/`; installed jars and the catalog are loaded by actions, so the tab's auto refresh does not hash jars again. Structure after "Orders Table" (search, pill filters with counts) and "Recipe Card" (icon row, text, footer with count and action) on 21st; shadcn `tabs`, `switch`, `checkbox`, `progress` and a Radix `toast` were added to `components/ui` |
| Saves tab | `app/(app)/servers/[id]/saves`, `components/servers/saves/*` | texts in `lib/i18n/messages/saves/`; the list comes from the machine through an action, a running change is polled every second, and the map catalogue stays mounted beside the saves so a search survives. Files dragged onto a page go through `lib/gestures/use-file-drop.ts`; an author's HTML is shown by `components/packs/rich-text.tsx` |
| Voice tab | `app/(app)/servers/[id]/voice`, `components/servers/voice/*` | texts in `lib/i18n/messages/voice/`; ready pictures and icons in `public/voice/`, named by `server/voice/domain/looks.rs` |
| Modpacks | `app/(app)/servers/new/in/[game]/packs/**`, `components/packs/*` | texts in `lib/i18n/messages/packs/`; the catalogue scrolls inside its tile and searches as you type (`use-pack-search.ts`); a pack opens in a `Dialog`; descriptions are cleaned by the server (`rich-text.tsx`); `ServerPack` is the tile on the Mods tab and in the settings |
| Game pages | `app/(app)/games/**`, `components/games/*` | `BannerHeader` (game banner, overlapping icon, title row) is shared by server and game pages; `FactList` (pills) and `ValueGrid` (name and value cells) live in `components/app`; the egg editor is a monospace shadcn `textarea` field of `ActionForm` |
| Machine pages | `app/(app)/machines/**`, `components/machines/*` | cards with the OS logo (`OsIcon`, glyphs from `simple-icons`, CC0), status and hardware; the detail page has CPU, memory, disk and uptime tiles (`MetricTile`), usage charts with a period switch (`HistorySection`, `HistoryChart` on the shadcn `chart` block over Recharts), the busiest programs (`ProcessList`) and System and Agent lists (`DetailList`, `components/app`); machine texts live in `lib/i18n/messages/machines/`; the add page shows the join command through `ActionForm`'s `result` render prop; `CopyButton` (`components/app`) after Origin UI's copy button with tooltip (21st) |
| Landing | `components/site/landing/*` | hero structure from the upstash.com hero (21st Sites), React Bits `ShinyText` and `SpotlightCard` |

## Pages that share a frame

What stays on screen between two pages belongs in a `layout.tsx`: the router keeps a
layout mounted, while a header inside the pages is thrown away and built again,
which restarts its pictures and animations. A page never draws a frame that its
neighbour draws too.

`servers/[id]/layout.tsx` is the model. `TabPanels` also keeps every opened tab
in a hidden React `Activity`, so filters, drafts, scroll places and lists are
still there on return, and the tab shows at once while its data is loaded again.
Three rules follow for a tab's components:

- effects stop when the tab is hidden and run again when it is shown: a poll goes
  on from where it was, and an effect that resets something compares with what it
  saw last;
- `useUnsaved(changed)` reports a draft: the tab gets a dot, and leaving the
  server asks first;
- the server header looks the same on every tab.

## Touch

`lib/gestures/use-drag.ts` follows one finger along one axis and leaves alone
what scrolls by itself, sliders, and the 24 px at the sides where iOS and Android
have their back gesture. The innermost element that can use a drag gets it.

| Gesture | Where |
| --- | --- |
| Swipe sideways to the next or previous one | server tabs, settings sections (`SettingsPanes`), steps of a `StepForm` |
| Pull down to reload | every page of the installed app (`PullToRefresh`); a browser has its own |
| Pull a drawer down | every `Dialog`, `AlertDialog` and `Sheet` on phones and tablets, the menu too |

Every gesture has a button that does the same. On phones the `Dock` at the lower
edge leads to the main places; `--bar` and `--dock` are the heights of the bars
with the safe areas of the screen.

### Drawers

`Dialog`, `AlertDialog` and `Sheet` from `components/ui` turn into shadcn's drawer
(Vaul) by themselves on a screen narrower than 768 px or used with a finger
(`hooks/use-touch-screen.ts`). Write the dialog once; its `className` lays out the
content in both forms, and a width such as `sm:max-w-xl` centres it on a tablet.

- An open one keeps its form when the window is resized.
- A drawer opened by mistake closes with a tap beside it; an `AlertDialog` waits
  for an answer or a pull down, which counts as cancel.
- A scroller whose first line is at the bottom (`flex-col-reverse`) needs
  `data-vaul-no-drag`.

### Selects

`OptionSelect` (`components/app/option-select.tsx`) is shadcn's select over a list of
`{ value, label }`, and like the menus it needs JavaScript; do not write a `<select>`. An empty value works as a choice, such as
"All games", and `name` sends the choice with a form.

## Loading

- A submit `Button` shows a tumbling cube by itself while its form is sent; other
  buttons take `pending`. Beside text it is `CubeSpinner`.
- `CubeLoader` stands for a panel that is on its way, `Skeleton` for content whose
  shape is known.
- `NavBeam` runs under the top bar when the next page takes longer than 140 ms.

## Game wall and live banners

`components/scene` draws two things with WebGL and no 3D library:

- `GameWall`: a curved wall of game covers that turns around the viewer, on the
  landing and sign-in pages. A game sleeps at the sides and wakes up in the
  middle; a mouse or a finger can turn it. The covers come from `/art/steam`; an
  instance without them shows the scenes that ship with Demand.
- `LiveBanner`: the picture in a server's header under a shader that follows its
  state (`sceneState()`): night, energy, daylight or embers.

Both are decoration: hidden from assistive technology, paused off screen and in
hidden windows, still under reduced motion, and absent without WebGL.

## Motion

GSAP with `@gsap/react`, only through `lib/motion/gsap.ts`. `useGSAP` cleans up after
React, and `motionAllowed()` turns everything off under `prefers-reduced-motion`.

| What | Where |
|---|---|
| Blocks of a page rise in once per route: `data-reveal`, `data-reveal-group` for a list | `lib/motion/use-page-reveal.ts` |
| The mark behind the active link, tab or section glides to the next one | `lib/motion/use-glide.ts` |
| Steps of a form slide sideways | `components/forms/step-track.tsx` |
| Numbers roll, game covers tilt | `components/motion/*` |

GSAP is free to use under its [standard licence](https://gsap.com/standard-license),
which is not an open-source one.

## Installable app

The panel installs as an app (PWA) on phones and computers when it is opened
over HTTPS or on `localhost`.

- `public/app.<locale>.webmanifest` name the app, its icons and its start page, one
  for each language: the app opens in the language it was installed from.
- `public/sw.js` shows `public/offline.html` when a page cannot be loaded. It
  caches nothing else, because pages hold account data and must be fresh. Raise
  the number in `CACHE` after changing `offline.html` or the 192 px icon.
- `lib/pwa/install.ts` registers the worker and keeps the browser's install
  offer; `useInstall()` tells the sidebar and Settings → App and help what to show.
- `components/pwa/pwa.tsx` says when the device is offline.
- The colours in the manifest, the offline page and the icons repeat the dark
  theme as hex, since none of them can read `globals.css`.

## Artwork

`public/presets/<id>-{banner,cover,icon}.webp` are the project's own renders. Art of
Steam games is not in the repository: the panel fetches it from Steam and serves it
itself, see [games.md](domains/games.md#artwork).

## React Bits

React Bits components are licensed MIT with the Commons Clause, so they are not
committed: `npm run ui` downloads them into `components/` and `.gitignore` lists
them. Tailwind skips gitignored files, so `app/globals.css` adds them back with
`@source "../components/*.tsx"`.

## Adding a page

1. Add the route under `app/(app)/` and a signed-in loader that returns `viewer`.
2. Add the link to `appNav` in `lib/nav.ts` with a new `nav` key.
3. Add the strings to both catalogues.
