# Frontend

The control plane UI lives in `crates/control`: React pages rendered by volt.rs,
Tailwind CSS v4 and shadcn/ui.

## Theme and fonts

- Colours, radius and shadows come from the tweakcn `supabase` preset in
  `app/globals.css`. Components use tokens (`bg-primary`, `text-muted-foreground`),
  never literal colours.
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

Not yet translated: sign-in, sign-up, password reset, settings and admin pages.

## Layout

| Area | Files | Source |
|---|---|---|
| App shell | `components/app/app-shell.tsx`, `app-sidebar.tsx` | adapted from `@shadcnstore/app-1` over the shadcn `sidebar` |
| Navigation | `lib/nav.ts` | groups by domain; labels are catalogue keys |
| Domain pages | `app/(app)/{servers,libraries,machines,storage}` | shadcn `empty`; loaders in `server/console` until each domain module lands |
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
