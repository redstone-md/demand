//! `/heads/<name>?id=<uuid>`: a player's head as a 64x16 picture of all sides, for signed-in viewers, so the
//! panel is no open door to Mojang's API.

use std::time::Duration;

use bytes::Bytes;
use uuid::Uuid;
use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use super::Heads;
use super::domain::{cut, valid_name};
use crate::auth::presentation::guards::signed_in;
use crate::launcher::Launcher;

/// Players change their skin at any time.
const WORN: Duration = Duration::from_secs(300);

#[get("/heads/[name]", guard = signed_in)]
async fn head(ctx: Ctx) -> Result<Response> {
    let name = ctx.param("name").filter(|name| valid_name(name)).ok_or_else(Error::not_found)?;
    let id = ctx.query_param("id").and_then(|id| Uuid::parse_str(&id).ok());
    // Players of the launcher have skins Mojang knows nothing of.
    let launcher = &ctx.state::<Launcher>().service;
    let player = launcher.known(name, id).await.ok().flatten();
    if let Some(player) = &player
        && let Ok(Some(skin)) = launcher.skin_of(player).await
        && let Some(head) = cut(&skin)
    {
        return Ok(shown(head, WORN));
    }
    let head = ctx.state::<Heads>().service.head(name, id).await;
    let keep = if player.is_some() { head.keep.min(WORN) } else { head.keep };
    Ok(shown(head.picture, keep))
}

fn shown(picture: Bytes, keep: Duration) -> Response {
    let mut response = Response::with_type(StatusCode::OK, "image/png", picture)
        .header(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response.set_header("cache-control", &format!("private, max-age={}", keep.as_secs()));
    response
}
