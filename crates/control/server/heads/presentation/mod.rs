//! `/heads/<name>?id=<uuid>`: a player's head as a 64x16 picture of all sides, for signed-in viewers, so the
//! panel is no open door to Mojang's API.

use uuid::Uuid;
use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use super::Heads;
use super::domain::valid_name;
use crate::auth::presentation::guards::signed_in;

#[get("/heads/[name]", guard = signed_in)]
async fn head(ctx: Ctx) -> Result<Response> {
    let name = ctx.param("name").filter(|name| valid_name(name)).ok_or_else(Error::not_found)?;
    let id = ctx.query_param("id").and_then(|id| Uuid::parse_str(&id).ok());
    let head = ctx.state::<Heads>().service.head(name, id).await;
    let mut response = Response::with_type(StatusCode::OK, "image/png", head.picture)
        .header(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response.set_header("cache-control", &format!("private, max-age={}", head.keep.as_secs()));
    Ok(response)
}
