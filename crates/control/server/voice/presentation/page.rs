//! The Voice tab's loader. It reloads with the server's status, so the channels come through an action.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::servers::presentation::pages::{ServerDetailPage, detail};
use crate::voice::domain::VoiceLooks;

#[model]
struct VoicePage {
    detail: ServerDetailPage,
    /// The ready pictures and icons of channels.
    looks: VoiceLooks,
}

#[loader("/servers/[id]/voice", guard = signed_in)]
async fn voice(ctx: Ctx) -> Result<VoicePage> {
    Ok(VoicePage { detail: detail(&ctx, Capability::ServerView).await?, looks: VoiceLooks::all() })
}
