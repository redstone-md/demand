# Setup

Code: `crates/control/server/setup` and `crates/control/components/setup`.
Everything between an empty database and the first evening with friends.

## The code

A new instance makes a random 80-bit code and logs the link
`$APP_URL/setup?code=XXXX-XXXX-XXXX-XXXX` at every start until an account
exists. `demand setup link` prints it beside the running server.

- While there is no account, a middleware leads every page to `/setup`, and
  every other way to register is refused.
- The link stores the code in a signed, HTTP-only cookie and leaves the
  address bar. Without a right code the page only asks for one. Tries are
  limited per address.
- The first account, by password or OAuth, is created only with the code. The
  code is deleted with that, and the account becomes the admin.
- Instances that had an account before this feature have no code and never see
  the wizard.

## The machine of the panel

`demand setup machine <name>` issues a one-time join token for the installer.
Before there is an account the machine belongs to nobody; the first account
takes it over, also when it connects a little later.

## The wizard

| Step | Saves through |
|---|---|
| story | nothing; five animated beats |
| account | `found_instance`, or OAuth with `?setup=1` |
| your machines | `add_machine`, `add_cloud_account` |
| backups | `add_storage_target` and the drives' OAuth |
| extras: domain, CurseForge key | `connect_dns_zone`, `save_curseforge_key` |
| first server | `create_server` with automatic placement |
| done | `finish_setup` |

Each step saves at once with the same actions as the rest of the panel. The
step is kept in `instance_setup`, so a reload or another device goes on there;
fields that are not sent yet stay in the browser's session. Everything after
the account can be skipped. No step asks on which machine a game runs.

If a place for backups exists, the first server is backed up there after each
stop.

## Afterwards

- The dashboard of the first account shows a checklist (machine, backups,
  server, a friend invited) until all is done or it is closed.
- Settings → How it works, and the checklist, replay the story at `/tour`.
- An invited member sees `/welcome` once: who shares servers, what they may do
  and how sleeping servers behave.

Both "seen" marks are per account, in `user_marks`.
