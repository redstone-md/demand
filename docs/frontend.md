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
- A row of buttons is `flex flex-wrap`; a button's label wraps instead of leaving its card.

| Area | Files | Source |
|---|---|---|
| App shell | `components/app/app-shell.tsx`, `app-sidebar.tsx`, `sidebar-capacity.tsx`, `app-breadcrumbs.tsx` | adapted from `@shadcnstore/app-1` over the shadcn `sidebar`; the active link is a brand-coloured pill, a Machines shortcut sits above the user. The top bar is opaque with a bottom rule, as tall as the sidebar's logo row, and shows the page as breadcrumbs (shadcn `breadcrumb`, Origin UI layout): the sidebar section with its icon, then the pages below it from `crumbs` in the catalogue; phones show only the last crumb |
| Overview | `app/(app)/dashboard/page.tsx`, `components/dashboard/*`, `components/app/bento-tile.tsx` | variant 09 "Bento" of the console design canvas; the loader in `server/overview` sums up servers, players, machines, backups and 30-day cloud spend, and a new account sees three set-up steps with done marks |
| Navigation | `lib/nav.ts` | groups by domain; labels are catalogue keys |
| Libraries | `app/(app)/libraries/**`, `components/libraries/*` | cards and the server list with `PlacesBar` (one segment per running place); `useStartHint` words what a start would do from the loader's `StartPreview` and `SwapView`, on the library page and in the server page's `LibraryTile`; texts in `lib/i18n/messages/libraries/`. `DeleteForm` (`components/forms`) is the danger-zone button of servers and libraries |
| Storage | `app/(app)/storage`, `servers/[id]/backups` | targets as Bento cards; Backups tab polls jobs |
| Server pages | `app/(app)/servers/**`, `components/servers/*`, `components/games/game-art.tsx` | texts in `lib/i18n/messages/servers/`; header with game banner and icon, route-based tabs; settings use `ActionForm` `groups`, each a `FormSection` (title and text left, fields in a grid right), after the sectioned form layout of shadcn-studio `form-layout-02` (21st); `RunBadge` and `PowerButtons` (one small `Form` per action) sit in the header of every tab, and `ServerShell` reloads every tab through `useAutoRefresh` faster while a phase is changing |
| Server console | `components/servers/console/*` | log panel and side rail; header layout (search, level chips, line count) after 21st.dev's Log Viewer by klyv-ui; console tokens `--console`, `--console-foreground`, `--info`, `--warning`, `--event` in `app/globals.css`; `npm test` runs the line parser test with Node's test runner |
| Properties editor | `app/(app)/servers/[id]/properties`, `components/servers/properties/*` | typed `server.properties` fields in shadcn `tabs` with a change count per tab; field kinds, groups and defaults in `schema.ts`, the draft and diff as pure functions in `draft.ts`; a floating unsaved-changes bar (structure after 21st "Unsaved changes"), a diff `dialog`, and a MOTD preview drawn with Minecraft's 16 colours as inline styles, since they are game data rather than theme colours; texts in `lib/i18n/messages/properties/` |
| Players tab | `app/(app)/servers/[id]/players`, `components/servers/players/*` | texts in `lib/i18n/messages/servers/players.*.ts`; the count comes with the loader and its auto refresh, the lists from an action, and changes answer in the toasts of the plugins tab |
| Plugins tab | `app/(app)/servers/[id]/plugins`, `components/servers/plugins/*` | texts in `lib/i18n/messages/plugins/`; installed jars and the catalog are loaded by actions, so the tab's auto refresh does not hash jars again. Structure after "Orders Table" (search, pill filters with counts) and "Recipe Card" (icon row, text, footer with count and action) on 21st; shadcn `tabs`, `switch`, `checkbox`, `progress` and a Radix `toast` were added to `components/ui` |
| Game pages | `app/(app)/games/**`, `components/games/*` | `BannerHeader` (game banner, overlapping icon, title row) is shared by server and game pages; `FactList` (pills) and `ValueGrid` (name and value cells) live in `components/app`; the egg editor is a monospace shadcn `textarea` field of `ActionForm` |
| Machine pages | `app/(app)/machines/**`, `components/machines/*` | cards with the OS logo (`OsIcon`, glyphs from `simple-icons`, CC0), status and hardware; the detail page has CPU, memory, disk and uptime tiles (`MetricTile`), usage charts with a period switch (`HistorySection`, `HistoryChart` on the shadcn `chart` block over Recharts), the busiest programs (`ProcessList`) and System and Agent lists (`DetailList`, `components/app`); machine texts live in `lib/i18n/messages/machines/`; the add page shows the join command through `ActionForm`'s `result` render prop; `CopyButton` (`components/app`) after Origin UI's copy button with tooltip (21st) |
| Landing | `components/site/landing/*` | hero structure from the upstash.com hero (21st Sites), React Bits `ShinyText` and `SpotlightCard` |

## React Bits

React Bits components are licensed MIT with the Commons Clause, so they are not
committed: `npm run ui` downloads them into `components/` and `.gitignore` lists
them. Tailwind skips gitignored files, so `app/globals.css` adds them back with
`@source "../components/*.tsx"`.

## Adding a page

1. Add the route under `app/(app)/` and a signed-in loader that returns `viewer`.
2. Add the link to `appNav` in `lib/nav.ts` with a new `nav` key.
3. Add the strings to both catalogues.
