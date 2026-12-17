# Configuration

The control plane reads environment variables. In development, copy
`crates/control/.env.example` to `crates/control/.env.local`; `volt dev` and
`volt start` load it.

| Variable | Default | Description |
|---|---|---|
| `APP_URL` | `http://localhost:3000` | Public origin, used in OAuth callbacks and email links |
| `DATABASE_URL` | SQLite file at `data/app.db` | `sqlite://…`, `postgres://…`, `mysql://…` or `mongodb://…`; the matching cargo feature must be compiled in |
| `REDIS_URL` | unset | Sessions and rate limits in Redis; needs the `redis` feature |
| `VOLT_SECRET` | unset | 32+ random bytes that encrypt the session cookie; required by `volt start` |
| `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` | unset | GitHub sign-in; callback `$APP_URL/auth/github/callback` |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | unset | Google sign-in; callback `$APP_URL/auth/google/callback` |
| `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET` | unset | Discord sign-in; callback `$APP_URL/auth/discord/callback` |
| `SMTP_URL` | unset | Outgoing email, e.g. `smtps://user:password@smtp.example.com:465`; without it emails go to the log |
| `MAIL_FROM` | `Demand <no-reply@localhost>` | Sender of outgoing email |
| `TRUST_PROXY` | unset | `1` to read client addresses from `X-Forwarded-For` for rate limits |

## Cargo features

Database and cache drivers are features of `crates/control`. The default is
`sqlite` and `memory`; add `postgres`, `mysql`, `mongodb` or `redis` to switch
with only a URL:

```bash
cargo build --release -p demand-control --features postgres,redis
```

`crates/control/compose.yaml` starts local PostgreSQL, MySQL, MongoDB and
Redis for development: `docker compose up -d postgres redis`.
