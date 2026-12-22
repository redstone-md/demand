# Modpacks

## The CurseForge key

CurseForge's API needs a key. Each instance uses its own: create one for free at
[console.curseforge.com](https://console.curseforge.com), then either

- set `CURSEFORGE_API_KEY` for the control plane, or
- paste it on the Admin page. Demand checks it with the API and stores it sealed
  with the master key; it is never sent back to the browser.

The variable wins when both are set, and an empty one counts as unset. The key
contains `$`, which `.env` files, shells and Docker Compose expand: put it in
single quotes in `.env` and in a shell, and write `$$` for each `$` when it
stands directly in a compose file.

CurseForge's [API terms](https://support.curseforge.com/support/solutions/articles/9000207405)
forbid sharing the key and keeping data the API returned. So do not publish the
key or send it to others, and Demand keeps no copy of answers: identical requests
that run at the same time share one, and the next one asks again. Agents never
get the key. Files of authors who forbid downloads by other programs have no
download address; Demand does not guess one.

## The client

`crates/control/server/curseforge` is used by every module that needs
CurseForge: `ctx.state::<CurseForge>().service` has search, projects,
descriptions, files (by project or by id), changelogs, categories and
`direct_url`. CurseForge's download host wants the key, so `direct_url` asks it
from the control plane and returns the address it redirects to; that one goes to
the agent. Descriptions and changelogs are HTML by strangers: pass them through
`app::markup::clean_html` before they are shown. Without a key the calls answer
with a message that says an admin has to add one.
