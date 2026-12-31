//! `/api/v1`: what Relic asks a host. Version 1 of its protocol.

use serde::Deserialize;
use serde_json::Value;
use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use super::answer::{answered, bearer, empty, player, service};
use super::instances::instances;
use super::pictures::absolute;
use crate::auth::presentation::limits::RateLimit;
use crate::launcher::domain::{
    API_VERSION, Handshake, Manifest, Player, Post, SkinPart, Source, TokenKind, WirePalette,
};
use crate::packs::Packs;
use crate::packs::domain::Origin;

const HANDSHAKE: RateLimit = RateLimit::new("launcher-handshake", 120, 60);
const SIGN_IN: RateLimit = RateLimit::new("launcher-sign-in", 20, 300);
const REGISTER: RateLimit = RateLimit::new("launcher-register", 10, 600);
/// Attempts at one name, wherever they come from.
const NAME_ATTEMPTS: u64 = 20;
const NAME_WINDOW: std::time::Duration = std::time::Duration::from_secs(900);
/// How long the launcher waits to hear that its server starts; the start goes on without it.
const START: std::time::Duration = std::time::Duration::from_secs(8);
/// Nothing under a digest ever changes.
const FOREVER: HeaderValue = HeaderValue::from_static("private, max-age=31536000, immutable");

#[get("/api/v1/handshake")]
async fn handshake(ctx: Ctx) -> Response {
    answered(hello(&ctx).await)
}

async fn hello(ctx: &Ctx) -> Result<Response> {
    HANDSHAKE.check(ctx).await?;
    let viewer = match bearer(ctx.headers()) {
        Some(token) => service(ctx).signed_in(token, TokenKind::Launcher).await?.map(|(player, _)| player),
        None => None,
    };
    let look = service(ctx).look().await?;
    let links = look.links.iter().map(|link| json!({ "label": link.label, "url": link.url, "icon": link.icon() }));
    Ok(Response::json(&Handshake {
        api_version: API_VERSION,
        server_name: look.name,
        registration: "strict_invite",
        yggdrasil_url: service(ctx).login_url(),
        theme: json!({
            "palette": WirePalette::from(look.palette),
            "logo_url": look.logo_url.map(|url| absolute(ctx, url)),
            "background_url": look.background_url.map(|url| absolute(ctx, url)),
        }),
        links: links.collect(),
        instances: instances(ctx, viewer.as_ref()).await?,
    }))
}

#[get("/api/v1/news")]
async fn news(ctx: Ctx) -> Response {
    answered(
        service(&ctx)
            .news()
            .await
            .map(|news| Response::json(&news.into_iter().map(|post| posted(&ctx, post)).collect::<Vec<_>>())),
    )
}

fn posted(ctx: &Ctx, post: Post) -> Value {
    let Post { id, title, body, published_at, image_url } = post;
    let image_url = image_url.map(|url| absolute(ctx, url));
    json!({ "id": id, "title": title, "body": body, "published_at": published_at, "image_url": image_url })
}

#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
    invite: Option<String>,
}

#[post("/api/v1/auth/login")]
async fn login(ctx: Ctx) -> Response {
    let entered = async {
        SIGN_IN.check(&ctx).await?;
        let Credentials { username, password, .. } = ctx.json()?;
        attempt(&ctx, &username).await?;
        let (player, token) = service(&ctx).sign_in(&username, password).await?;
        Ok(Response::json(&json!({ "user": account(&ctx, &player).await?, "token": token })))
    };
    answered(entered.await)
}

#[post("/api/v1/auth/register")]
async fn register(ctx: Ctx) -> Response {
    let made = async {
        REGISTER.check(&ctx).await?;
        let Credentials { username, password, invite } = ctx.json()?;
        let (player, token) = service(&ctx).register(&username, password, &invite.unwrap_or_default()).await?;
        Ok(Response::json(&json!({ "user": account(&ctx, &player).await?, "token": token }))
            .status(StatusCode::CREATED))
    };
    answered(made.await)
}

#[post("/api/v1/auth/reset")]
async fn reset(ctx: Ctx) -> Response {
    #[derive(Deserialize)]
    struct Reset {
        username: String,
        code: String,
        password: String,
    }
    let set = async {
        SIGN_IN.check(&ctx).await?;
        let Reset { username, code, password } = ctx.json()?;
        attempt(&ctx, &username).await?;
        service(&ctx).reset(&username, &code, password).await?;
        Ok(empty())
    };
    answered(set.await)
}

#[get("/api/v1/auth/me")]
async fn me(ctx: Ctx) -> Response {
    let read = async { Ok(Response::json(&account(&ctx, &player(&ctx).await?).await?)) };
    answered(read.await)
}

#[post("/api/v1/auth/logout")]
async fn logout(ctx: Ctx) -> Response {
    let ended = async {
        if let Some(token) = bearer(ctx.headers()) {
            service(&ctx).close(token).await?;
        }
        Ok(empty())
    };
    answered(ended.await)
}

#[post("/api/v1/account/password")]
async fn password(ctx: Ctx) -> Response {
    #[derive(Deserialize)]
    struct Change {
        current: String,
        new: String,
    }
    let changed = async {
        SIGN_IN.check(&ctx).await?;
        attempt(&ctx, &player(&ctx).await?.name).await?;
        let Change { current, new } = ctx.json()?;
        service(&ctx).change_password(bearer(ctx.headers()).unwrap_or_default(), current, new).await?;
        Ok(empty())
    };
    answered(changed.await)
}

/// The launcher is about to start the game, which is when a sleeping server is started too.
#[post("/api/v1/account/game-session")]
async fn game_session(ctx: Ctx) -> Response {
    let opened = async {
        let player = player(&ctx).await?;
        let (token, client_token) = service(&ctx).open_game(&player, None).await?;
        if let Some(server_id) = service(&ctx).set_out(&player.id) {
            let service = service(&ctx).clone();
            let started = tokio::spawn(async move {
                if let Err(error) = service.play(&server_id).await {
                    voltrs::log::warn(&format!("the launcher could not start a server: {error}"));
                }
            });
            // The launcher asks right after this whether the server is up, and joins only if so.
            let _ = tokio::time::timeout(START, started).await;
        }
        let profile = json!({ "id": player.profile_id, "name": player.name });
        Ok(Response::json(&json!({ "access_token": token, "client_token": client_token, "profile": profile })))
    };
    answered(opened.await)
}

#[get("/api/v1/instances/[id]/manifest")]
async fn manifest(ctx: Ctx) -> Response {
    let read = async {
        let player = player(&ctx).await?;
        let id = ctx.param("id").unwrap_or_default().to_owned();
        let listed = service(&ctx).listed_server(&id).await?.ok_or_else(Error::not_found)?;
        let content = service(&ctx).content(&id).await.ok_or_else(Error::not_found)?;
        service(&ctx).choose(&player.id, &id);
        Ok(Response::json(&Manifest::new(&listed, (*content).clone())))
    };
    answered(read.await)
}

/// A file of a server: from here, or from the site that publishes it.
#[get("/api/v1/instances/[id]/blobs/[sha256]")]
async fn blob(ctx: Ctx) -> Response {
    let found = async {
        player(&ctx).await?;
        let id = ctx.param("id").unwrap_or_default();
        let sha256 = ctx.param("sha256").unwrap_or_default();
        service(&ctx).listed_server(id).await?.ok_or_else(Error::not_found)?;
        let content = service(&ctx).content(id).await.ok_or_else(Error::not_found)?;
        let source = match content.file(sha256) {
            Some(file) => &file.source,
            None if content.has_icon(sha256) => &Source::Kept,
            None => return Err(Error::not_found()),
        };
        let url = match source {
            Source::Kept => {
                let bytes = service(&ctx).kept(sha256).await.ok_or_else(Error::not_found)?;
                let response = Response::with_type(StatusCode::OK, "application/octet-stream", bytes);
                return Ok(response.header(header::CACHE_CONTROL, FOREVER));
            }
            Source::Web { url } => url.clone(),
            Source::Curseforge { project, file } => {
                let origin = Origin::Curseforge { project: *project, file: *file };
                ctx.state::<Packs>().service().address_of(origin, "").await?
            }
        };
        Ok(Response::redirect(StatusCode::FOUND, &url))
    };
    answered(found.await)
}

/// Counts attempts at a name's password.
async fn attempt(ctx: &Ctx, name: &str) -> Result<()> {
    let key = format!("rate:launcher-name:{}", name.to_ascii_lowercase());
    if ctx.state::<crate::app::Services>().cache.hit(&key, NAME_WINDOW).await? > NAME_ATTEMPTS {
        return Err(Error::new(StatusCode::TOO_MANY_REQUESTS, "Too many attempts. Try again in a few minutes."));
    }
    Ok(())
}

/// The player as the launcher knows them.
pub(super) async fn account(ctx: &Ctx, player: &Player) -> Result<Value> {
    let worn = service(ctx).worn(std::slice::from_ref(player)).await?;
    let on = |part: SkinPart| worn.iter().find(|texture| texture.part == part);
    let (skin, cape) = (on(SkinPart::Skin), on(SkinPart::Cape));
    Ok(json!({
        "id": player.id,
        "username": player.name,
        "role": "player",
        "status": "active",
        "skin_sha256": skin.map(|skin| &skin.sha256),
        "skin_model": if skin.is_some_and(|skin| skin.slim) { "slim" } else { "classic" },
        "cape_sha256": cape.map(|cape| &cape.sha256),
    }))
}
