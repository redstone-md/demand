# API and MCP

Scripts and AI agents manage Demand with the same rights as the account they act for. Everything the web
panel does is reachable: each panel action is an HTTP call, each page's data is a JSON read, and the MCP
endpoint offers both as tools.

## Authentication

Create a token in **Settings → Apps and tokens** and send it with every request:

```
Authorization: Bearer dmd_pat_...
```

The token acts as its account, with the account's roles and team grants. A browser session cookie works
too. AI apps that support OAuth, such as ChatGPT, need no token: see [Connected apps](#connected-apps).

## HTTP API

| Call | What it does |
| --- | --- |
| `POST /_volt/action/<name>` with a JSON body | runs a panel action, such as `power_server` or `create_server`; answers `{"data": ...}` or `{"error": {"status", "message", "fieldErrors"?}}` |
| `GET /_volt/data?path=/servers/<id>` | the data the page at that path shows, with its `route`, `params` and `searchParams` |

Action names, inputs and outputs are in `crates/control/.volt/types/api.ts` (`npx volt sdk` regenerates
it): `createAction<Input, Output>("name")`. Page routes with data are the `Loaders` interface in the same
file.

```bash
curl -X POST https://demand.example.com/_volt/action/power_server \
  -H "Authorization: Bearer $DEMAND_TOKEN" -H "content-type: application/json" \
  -d '{"id": "<server id>", "action": "start"}'
```

## MCP

`https://<domain>/mcp` speaks the Model Context Protocol over Streamable HTTP (protocol revisions
2025-06-18, 2025-03-26 and 2024-11-05). It answers with JSON, keeps no session and opens no event stream:
`GET` and `DELETE` answer 405. Without a valid token it answers 401 with `WWW-Authenticate: Bearer`, which
names the OAuth metadata below.

Tools:

- every panel action, named as in the HTTP API; its description carries the input and output as
  TypeScript. Results come back as JSON text and, for objects, as structured content. A refused or invalid
  call is a result with `isError: true` and the message and field errors.
- `list_pages`: the page routes that have data, such as `/servers/[id]`.
- `read_page` `{ "path": "/servers/<id>" }`: that page's data.

Tools that change nothing carry `readOnlyHint: true`; clients may call them without asking.

Actions that only make sense in a browser are not tools: `sign_in`, `sign_up`, `sign_out`,
`forgot_password`, `reset_password`, `register_with_invite`, `verify_email`, `resend_verification`.
Nor are the actions that need a browser session and refuse any token: `change_password`,
`unlink_account`, `revoke_session`, `revoke_other_sessions`, `delete_account`, `create_api_token`,
`revoke_api_token`, `approve_app`, `decline_app`, `disconnect_app`.

### Connected apps

ChatGPT, Claude and other clients that speak OAuth need only the address `https://<domain>/mcp`:

1. The person enters the address in the app and chooses OAuth, with no client ID or secret.
2. The app opens the panel, which asks for sign-in if needed and then whether to let the app in, and how far:
   - **View only** (`view`): `list_pages`, `read_page` and the tools that only read, such as `read_console`. Not
     offered are `read_file`, `server_backup_password`, `launcher_state` and `launcher_studio`, which give away
     files, passwords and invite codes; for the same reason `/notifications` and the launcher's pages are refused.
     Settings the panel shows on a page are visible, passwords in them included.
   - **Full control** (`manage`): every tool, with the account's own rights.
3. **Settings → Apps and tokens** lists the apps and disconnects them.

The panel is its own authorization server, an OAuth 2.1 one for public clients:

| Address | What it is |
| --- | --- |
| `/.well-known/oauth-protected-resource/mcp` | protected resource metadata (RFC 9728) |
| `/.well-known/oauth-authorization-server` | authorization server metadata (RFC 8414) |
| `POST /oauth/register` | dynamic client registration (RFC 7591), 20 per address in 10 minutes |
| `/oauth/authorize` | the page where the person decides; answers with `code`, `state` and `iss` (RFC 9207) |
| `POST /oauth/token` | `authorization_code` and `refresh_token` grants, client authentication `none` |

- PKCE with `S256` is required. A code lives 5 minutes and works once; a second use ends the connection.
- Redirect addresses are `https`, or `http` on `localhost` and loopback addresses, where the port may differ.
  Everything else must match what the app registered.
- `resource`, when sent, must be the panel's address or its `/mcp`.
- An access token (`dmd_oat_`) lives an hour. A refresh token (`dmd_ort_`) lives 90 days and is replaced at each
  use; the replaced one works for another minute. Any older one that comes back ends the connection.
- The tokens open `/mcp` and the page data its tools read, not the HTTP API.
- An app registered more than 90 days ago without a connection is forgotten and has to be added again.

`APP_URL` must be the address people open, with `https`: the metadata is built from it.

### Client setup

With a token in place of OAuth:


Claude Code:

```bash
claude mcp add --transport http demand https://demand.example.com/mcp --header "Authorization: Bearer dmd_pat_..."
```

Clients with a JSON configuration (Cursor, Claude Desktop through a remote connector, others):

```json
{
  "mcpServers": {
    "demand": {
      "type": "http",
      "url": "https://demand.example.com/mcp",
      "headers": { "Authorization": "Bearer dmd_pat_..." }
    }
  }
}
```

Behind Caddy from `deploy/compose.caddy.yaml` nothing else is needed: it forwards every path, `/mcp`, `/oauth`
and `/.well-known` included, to the panel.

Code: `crates/control/server/mcp/` and `crates/control/server/connections/`.
