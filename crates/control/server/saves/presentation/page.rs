//! The saves tab's loader. It stays light, since the tab reloads with the server's status: the saves themselves
//! come from the machine through an action.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::servers::application::MAX_UPLOAD;
use crate::servers::presentation::pages::{ServerDetailPage, detail};

#[model]
struct SavesPage {
    detail: ServerDetailPage,
    /// The largest part of an upload, in bytes.
    max_part: u64,
}

#[loader("/servers/[id]/saves", guard = signed_in)]
async fn saves(ctx: Ctx) -> Result<SavesPage> {
    Ok(SavesPage { detail: detail(&ctx, Capability::ServerFiles).await?, max_part: MAX_UPLOAD as u64 })
}
