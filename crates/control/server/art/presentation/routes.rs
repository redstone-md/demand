//! `/art/steam/<app>/<asset>` and `/art/custom/<id>`: every picture comes from the panel, so a player's
//! browser never calls Steam. Neither asks for a session. Steam's artwork is public. An uploaded picture's id
//! is 122 random bits that only pages of its server or egg show, and it changes with every upload.

use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use crate::art::Art;
use crate::art::domain::{Asset, Picture, game};

/// The address changes with the picture, so a browser never has to ask again.
const FOREVER: &str = "max-age=31536000, immutable";
const DAY: &str = "public, max-age=86400";

#[get("/art/steam/[app]/[asset]")]
async fn steam(ctx: Ctx) -> Response {
    let app = ctx.param("app").and_then(|app| app.parse().ok());
    let asset = ctx.param("asset").and_then(Asset::parse);
    let (Some(app), Some(asset), Some(steam)) = (app, asset, &ctx.state::<Art>().steam) else { return missing() };
    let Some(picture) = steam.get(app, asset).await else { return missing() };
    let current = game(app).map(|game| game.version(asset));
    // An old address still answers, but with today's picture.
    let forever = current.is_some() && ctx.query_param("v") == current;
    show(picture, if forever { format!("public, {FOREVER}") } else { DAY.into() })
}

#[get("/art/custom/[id]")]
async fn custom(ctx: Ctx) -> Result<Response> {
    let id = ctx.param("id").unwrap_or_default();
    Ok(match ctx.state::<Art>().service.picture(id).await? {
        Some(picture) => show(picture, format!("private, {FOREVER}")),
        None => missing(),
    })
}

fn show(picture: Picture, cache: String) -> Response {
    let mut response = Response::with_type(StatusCode::OK, picture.content_type, picture.bytes)
        .header(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"))
        // Opened on its own, a picture runs nothing even if a browser took it for a document.
        .header(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
    response.set_header("cache-control", &cache);
    response
}

/// Not cached for long: Steam may be reachable again in a minute.
fn missing() -> Response {
    let mut response = Response::empty(StatusCode::NOT_FOUND);
    response.set_header("cache-control", "public, max-age=60");
    response
}
