//! `/api/yggdrasil`: the login server of launcher players, in the form of Mojang's that authlib-injector defines.
//! Games announce a join here, servers ask whether it is true.

use serde::Deserialize;
use serde_json::Value;
use voltrs::prelude::*;

use super::answer::{empty, service};
use crate::auth::presentation::limits::RateLimit;
use crate::launcher::domain::{Player, TokenKind};

const SIGN_IN: RateLimit = RateLimit::new("launcher-sign-in", 20, 300);
/// Servers and games ask often, and many servers may share an address.
const ASK: RateLimit = RateLimit::new("launcher-login", 600, 60);
/// Names a server may ask about at once.
const MAX_NAMES: usize = 100;
const MAX_SECRET: usize = 128;
const BAD_TOKEN: &str = "Invalid token.";

/// Mojang's form of an error.
struct Refusal(StatusCode, &'static str, String);

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        let status = error.status();
        if status.is_server_error() {
            voltrs::log::error(&format!("the login server's request failed: {error}"));
            return Self(StatusCode::INTERNAL_SERVER_ERROR, "InternalServerError", "Something went wrong.".into());
        }
        let status = if status == StatusCode::UNAUTHORIZED { StatusCode::FORBIDDEN } else { status };
        let kind =
            if status == StatusCode::BAD_REQUEST { "IllegalArgumentException" } else { "ForbiddenOperationException" };
        Self(status, kind, error.message().to_owned())
    }
}

type Reply = Result<Response, Refusal>;

fn reply(reply: Reply) -> Response {
    reply.unwrap_or_else(|Refusal(status, error, message)| {
        Response::json(&json!({ "error": error, "errorMessage": message })).status(status)
    })
}

fn refused(message: &str) -> Refusal {
    Refusal(StatusCode::FORBIDDEN, "ForbiddenOperationException", message.into())
}

fn invalid(message: &str) -> Refusal {
    Refusal(StatusCode::BAD_REQUEST, "IllegalArgumentException", message.into())
}

fn brief(player: &Player) -> Value {
    json!({ "id": player.profile_id, "name": player.name })
}

async fn shown(ctx: &Ctx, player: Option<Player>) -> Reply {
    let Some(player) = player else { return Ok(empty()) };
    Ok(Response::json(&service(ctx).profile(&player).await?))
}

#[get("/api/yggdrasil")]
async fn meta(ctx: Ctx) -> Response {
    reply(service(&ctx).login_meta().await.map(|meta| Response::json(&meta)).map_err(Refusal::from))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignIn {
    username: String,
    password: String,
    client_token: Option<String>,
    #[serde(default)]
    request_user: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    access_token: String,
    client_token: Option<String>,
    selected_profile: Option<Value>,
    #[serde(default)]
    request_user: bool,
}

impl Session {
    /// The player of the token; one with another client token does not count.
    async fn player(&self, ctx: &Ctx) -> Result<(Player, String), Refusal> {
        let found = service(ctx).signed_in(&self.access_token, TokenKind::Game).await?;
        let known = |client: &String| self.client_token.as_ref().is_none_or(|given| given == client);
        found.filter(|(_, client)| known(client)).ok_or_else(|| refused(BAD_TOKEN))
    }
}

async fn opened(ctx: &Ctx, player: &Player, client: Option<String>, user: bool) -> Result<Value, Refusal> {
    if client.as_ref().is_some_and(|client| client.is_empty() || client.len() > MAX_SECRET) {
        return Err(invalid("Invalid client token."));
    }
    let (access, client) = service(ctx).open_game(player, client).await?;
    let mut answer = json!({ "accessToken": access, "clientToken": client, "selectedProfile": brief(player) });
    if user {
        answer["user"] = json!({ "id": player.profile_id, "properties": [] });
    }
    Ok(answer)
}

#[post("/api/yggdrasil/authserver/authenticate")]
async fn authenticate(ctx: Ctx) -> Response {
    let entered = async {
        SIGN_IN.check(&ctx).await?;
        let SignIn { username, password, client_token, request_user } = ctx.json()?;
        let player = service(&ctx).verify(&username, password).await?;
        let mut answer = opened(&ctx, &player, client_token, request_user).await?;
        answer["availableProfiles"] = json!([brief(&player)]);
        Ok(Response::json(&answer))
    };
    reply(entered.await)
}

#[post("/api/yggdrasil/authserver/refresh")]
async fn refresh(ctx: Ctx) -> Response {
    let renewed = async {
        ASK.check(&ctx).await?;
        let session: Session = ctx.json()?;
        let (player, client) = session.player(&ctx).await?;
        if session.selected_profile.is_some() {
            return Err(invalid("Access token already has a profile assigned."));
        }
        let answer = opened(&ctx, &player, Some(client), session.request_user).await?;
        service(&ctx).close(&session.access_token).await?;
        Ok(Response::json(&answer))
    };
    reply(renewed.await)
}

#[post("/api/yggdrasil/authserver/validate")]
async fn validate(ctx: Ctx) -> Response {
    let checked = async {
        ASK.check(&ctx).await?;
        ctx.json::<Session>()?.player(&ctx).await?;
        Ok(empty())
    };
    reply(checked.await)
}

#[post("/api/yggdrasil/authserver/invalidate")]
async fn invalidate(ctx: Ctx) -> Response {
    let ended = async {
        ASK.check(&ctx).await?;
        let session: Session = ctx.json()?;
        if service(&ctx).signed_in(&session.access_token, TokenKind::Game).await?.is_some() {
            service(&ctx).close(&session.access_token).await?;
        }
        Ok(empty())
    };
    reply(ended.await)
}

#[post("/api/yggdrasil/authserver/signout")]
async fn sign_out(ctx: Ctx) -> Response {
    let ended = async {
        SIGN_IN.check(&ctx).await?;
        let SignIn { username, password, .. } = ctx.json()?;
        let player = service(&ctx).verify(&username, password).await?;
        service(&ctx).close_games(&player).await?;
        Ok(empty())
    };
    reply(ended.await)
}

#[post("/api/yggdrasil/sessionserver/session/minecraft/join")]
async fn join(ctx: Ctx) -> Response {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Join {
        access_token: String,
        selected_profile: String,
        server_id: String,
    }
    let announced = async {
        ASK.check(&ctx).await?;
        let Join { access_token, selected_profile, server_id } = ctx.json()?;
        if server_id.is_empty() || server_id.len() > MAX_SECRET {
            return Err(invalid("Invalid server id."));
        }
        let session = service(&ctx).signed_in(&access_token, TokenKind::Game).await?;
        let (player, _) = session.ok_or_else(|| refused(BAD_TOKEN))?;
        if player.profile_id != selected_profile.replace('-', "") {
            return Err(refused(BAD_TOKEN));
        }
        service(&ctx).announce(&server_id, &player);
        Ok(empty())
    };
    reply(announced.await)
}

#[get("/api/yggdrasil/sessionserver/session/minecraft/hasJoined")]
async fn has_joined(ctx: Ctx) -> Response {
    let asked = async {
        ASK.check(&ctx).await?;
        let (name, secret) = (ctx.query_param("username"), ctx.query_param("serverId"));
        let (Some(name), Some(secret)) = (name, secret) else { return Ok(empty()) };
        let player = service(&ctx).joined(&secret, &name).await?;
        shown(&ctx, player).await
    };
    reply(asked.await)
}

#[get("/api/yggdrasil/sessionserver/session/minecraft/profile/[id]")]
async fn by_id(ctx: Ctx) -> Response {
    let asked = async {
        ASK.check(&ctx).await?;
        let id = ctx.param("id").unwrap_or_default().replace('-', "").to_ascii_lowercase();
        let player = service(&ctx).by_profile(&id).await?;
        shown(&ctx, player).await
    };
    reply(asked.await)
}

/// Ids by name, also of names nobody has registered: a server asks when someone is put on its whitelist.
#[post("/api/yggdrasil/api/profiles/minecraft")]
async fn by_names(ctx: Ctx) -> Response {
    let asked = async {
        ASK.check(&ctx).await?;
        let names: Vec<String> = ctx.json()?;
        if names.len() > MAX_NAMES {
            return Err(invalid("Too many names."));
        }
        let mut found = Vec::with_capacity(names.len());
        for name in names {
            if let Some(name) = service(&ctx).spelled(&name).await? {
                found.push(json!({ "id": crate::launcher::domain::profile_id(&name), "name": name }));
            }
        }
        Ok(Response::json(&found))
    };
    reply(asked.await)
}
