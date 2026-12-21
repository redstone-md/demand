# API and MCP

Scripts and AI agents manage Demand with the same rights as the account they act for. Everything the web
panel does is reachable: each panel action is an HTTP call, each page's data is a JSON read, and the MCP
endpoint offers both as tools.

## Authentication

Create a token in **Settings → API tokens** and send it with every request:

```
Authorization: Bearer dmd_pat_...
```

The token acts as its account, with the account's roles and team grants. A browser session cookie works
too.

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
`GET` and `DELETE` answer 405. Without a valid token it answers 401 with `WWW-Authenticate: Bearer`.

Tools:

- every panel action, named as in the HTTP API; its description carries the input and output as
  TypeScript. Results come back as JSON text and, for objects, as structured content. A refused or invalid
  call is a result with `isError: true` and the message and field errors.
- `list_pages`: the page routes that have data, such as `/servers/[id]`.
- `read_page` `{ "path": "/servers/<id>" }`: that page's data.

Actions that only make sense in a browser are not tools: `sign_in`, `sign_up`, `sign_out`,
`forgot_password`, `reset_password`, `register_with_invite`, `verify_email`, `resend_verification`.
Nor are the actions that need a browser session and refuse an API token: `change_password`,
`unlink_account`, `revoke_session`, `revoke_other_sessions`, `delete_account`, `create_api_token`,
`revoke_api_token`.

### Client setup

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

Behind Caddy from `deploy/compose.caddy.yaml` nothing else is needed: it forwards every path, `/mcp`
included, to the panel.

Code: `crates/control/server/mcp/`.
