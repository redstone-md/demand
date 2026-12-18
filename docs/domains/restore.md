# Restore without Demand

`demand-restore` (`crates/restore`) restores a server's backups when its
Demand instance, or the whole Demand host, is gone. It needs the recovery kit
and access to the storage; it does not talk to Demand.

```sh
demand-restore                          # prompts for everything
demand-restore --kit kit.json --server Survival --snapshot latest --out ./survival
demand-restore list --kit kit.json      # every server and its snapshots
```

The interactive flow: pick a server from the kit, see its snapshots (time,
id, file count, size; newest first), pick one (the latest by default), pick
an empty or new output folder, restore with a progress bar, and compare the
restored files and bytes with what the snapshot holds. Without a terminal
nothing is asked: a missing value is an error naming its flag, and the
snapshot defaults to the latest.

Storage credentials are asked at run time, or read from flags or variables,
and kept in memory only:

| Kit service | Asked for | Flags / variables |
|---|---|---|
| `s3` | access key id, secret, optional session token | `--access-key-id`, `DEMAND_RESTORE_ACCESS_KEY_ID`, `DEMAND_RESTORE_SECRET_ACCESS_KEY`, `DEMAND_RESTORE_SESSION_TOKEN` |
| `s3`, kind `managed` | the same; Demand issued these keys per job, so after the instance is lost **the Demand operator** must supply keys that can read `<bucket>/<account id>/` | the same |
| `fs` | the folder that holds the repositories, default the kit's `root` | `--local-root` |
| `gdrive`, `dropbox`, `onedrive`, `yandex-disk` | a browser sign-in | `--client-id`, `--client-secret`, `DEMAND_RESTORE_<DRIVE>_CLIENT_ID`, `DEMAND_RESTORE_<DRIVE>_CLIENT_SECRET`, `--access-token`, `--redirect-port` |

Drive sign-in is the authorization code flow with PKCE for desktop apps
(RFC 8252): the tool listens on `http://127.0.0.1:<random port>/callback`,
opens the browser at the provider's consent page (and prints the URL), and
trades the code for an access token. It asks for read-only scopes where the
provider has one that reaches Demand's folder (`Files.Read` on OneDrive, no
`files.content.write` on Dropbox). `<DRIVE>` is `GDRIVE`, `DROPBOX`,
`ONEDRIVE` or `YANDEX_DISK`.

The desktop OAuth app is registered by whoever distributes the tool, and it
must be able to see what Demand wrote:

- **Google Drive:** with no client given, the tool signs in with the
  desktop client built into Demand, the one the panel uses when
  `GDRIVE_CLIENT_ID` is unset. `drive.file` only reaches files created by the
  same Google Cloud project, so if the panel used your own web client, add an
  OAuth client of type "Desktop app" in that project and pass it with
  `--client-id` and `--client-secret`. Google accepts any loopback port.
- **Dropbox:** the app folder belongs to one app, so use Demand's app key
  (PKCE needs no secret) and register
  `http://127.0.0.1:<port>/callback` as a redirect URI; pass the same port
  with `--redirect-port`.
- **OneDrive:** in a registration that allows personal accounts, add
  `http://127.0.0.1/callback` to `replyUrlsWithType` in the app manifest
  (the portal only offers `http://localhost`). Microsoft ignores the port of
  a loopback address but matches the path.
- **Yandex Disk:** any app with the Disk scopes; register the redirect URI
  with a fixed port and pass `--redirect-port`.

With `--access-token` the sign-in is skipped. The token must outlive the
restore: access tokens last an hour at Google and Microsoft.

## Builds

```sh
cargo build -p demand-restore                       # debug, target/debug/demand-restore
cargo build -p demand-restore --release             # lean: LTO, one codegen unit, stripped
```

The binary depends on `demand-backup-core` (`crates/backup-core`, shared with
the agent: opening a repository's storage, listing and restoring snapshots),
`demand-oauth-clients` (the built-in Google Drive client, shared with control),
`rustic_core`, `clap`, `dialoguer`, `indicatif`, `oauth2` and `webbrowser`;
not on control or volt. `rustic_backend`'s `opendal` feature compiles 24
OpenDAL services (23 on Windows; S3, fs and the four drives among them) and
cannot be narrowed, so the binary carries them.

Cross-compiling from one machine, with the Rust targets added by `rustup
target add <target>`:

| Target | Command | Notes |
|---|---|---|
| Linux x86_64, static | `cargo zigbuild -p demand-restore --release --target x86_64-unknown-linux-musl` | [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild) with Zig installed |
| Linux arm64 | `cargo zigbuild -p demand-restore --release --target aarch64-unknown-linux-musl` | the same |
| Windows x86_64 | `cargo xwin build -p demand-restore --release --target x86_64-pc-windows-msvc` | [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) downloads the MSVC SDK |
| macOS arm64 / x86_64 | `cargo build -p demand-restore --release --target aarch64-apple-darwin` (and `x86_64-apple-darwin`) | on a Mac; `cargo zigbuild` works from Linux with a macOS SDK |

The TLS stack is rustls with `ring`, so no OpenSSL is needed on any target.

