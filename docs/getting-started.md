# Getting started

To use Demand, run the [install command](deployment.md#install-the-panel) and
follow the wizard. This page is for working on its code.

## Prerequisites

| Tool | Version |
|---|---|
| Rust | 1.88 or newer (CI uses stable) |
| Node.js | 22 |
| npm | 10 |

## Run the control plane

```bash
git clone https://github.com/redstone-md/demand.git
cd demand/crates/control
npm install
npm run ui
npm run dev
```

Open http://localhost:3000. With no configuration it uses a SQLite file in
`crates/control/data/` and prints emails to the log. The log also shows the link
that opens the [setup wizard](domains/setup.md), where you create the first
account, the admin.

`npm run ui` downloads the React Bits components the pages use. Their licence
does not allow shipping them in this repository, so they are listed in
`.gitignore`.

## Checks

From the repository root:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

From `crates/control`. `volt sdk` writes the typed `@volt/api` client into `.volt/`, which `volt dev` and `volt build` also do; a fresh clone needs it before the type check:

```bash
npx volt sdk
```

```bash
npm run typecheck
npm test
```

## Production build

```bash
cd crates/control
npm run build
VOLT_SECRET="$(openssl rand -base64 48)" npm run start
```

`npm run build` compiles the Rust server in release mode and writes the
binary to `target/release/demand` at the repository root.

To run it in Docker instead, see [deployment.md](deployment.md): releases
publish the images built from `deploy/docker/`, and `deploy/compose.yaml`
starts them.

## Layout of the control plane

```
crates/control/
├── server/          # Rust: main.rs, modules.rs, app/, config.rs, db/, cache/, mail/
│   └── auth/        # accounts: domain/, application/, infrastructure/, oauth/, presentation/
├── app/             # pages: (site), (auth), (app), admin
├── components/      # site, auth, app shell, forms, settings; ui/ is shadcn/ui
└── lib/nav.ts       # header, sidebar and admin links
```

Each feature is a `Module` (`server/app/module.rs`) with its own migrations,
loaders and actions. A new domain copies the layout of `server/auth`,
implements `Module` and is listed in `server/modules.rs`. Guards live in
`server/auth/presentation/guards.rs`.

The base comes from the volt.rs `fullstack` template; see
[ADR 0001](adr/0001-use-volt-rs.md).
