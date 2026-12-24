//! Skins and capes: players put them on in the launcher, games load them by their digest.

use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use super::answer::{answered, player, service};
use super::api::account;
use crate::auth::presentation::limits::RateLimit;
use crate::launcher::domain::SkinPart;

const CHANGE: RateLimit = RateLimit::new("launcher-skin", 30, 600);
/// Nothing under a digest ever changes.
const FOREVER: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");

fn part(ctx: &Ctx) -> Result<SkinPart> {
    ctx.param("part").and_then(SkinPart::parse).ok_or_else(Error::not_found)
}

/// The body is the picture itself.
#[put("/api/v1/account/[part]")]
async fn put_on(ctx: Ctx) -> Response {
    let changed = async {
        let (part, player) = (part(&ctx)?, player(&ctx).await?);
        CHANGE.check(&ctx).await?;
        let slim = ctx.query_param("model").as_deref() == Some("slim");
        service(&ctx).wear(&player.id, part, ctx.body(), slim).await?;
        Ok(Response::json(&account(&ctx, &player).await?))
    };
    answered(changed.await)
}

#[delete("/api/v1/account/[part]")]
async fn take_off(ctx: Ctx) -> Response {
    let changed = async {
        let (part, player) = (part(&ctx)?, player(&ctx).await?);
        service(&ctx).take_off(&player.id, part).await?;
        Ok(Response::json(&account(&ctx, &player).await?))
    };
    answered(changed.await)
}

/// Open to all: games ask without a token.
#[get("/api/yggdrasil/textures/[sha256]")]
async fn texture(ctx: Ctx) -> Response {
    let found = async {
        let sha256 = ctx.param("sha256").filter(|digest| digest.len() == 64).ok_or_else(Error::not_found)?;
        let png = service(&ctx).texture(sha256).await?.ok_or_else(Error::not_found)?;
        let response = Response::with_type(StatusCode::OK, "image/png", png);
        Ok(response
            .header(header::CACHE_CONTROL, FOREVER)
            .header(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")))
    };
    answered(found.await)
}
