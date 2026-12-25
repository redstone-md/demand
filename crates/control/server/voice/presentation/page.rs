//! The Voice tab's loader. It reloads with the server's status, so the channels come through an action.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::servers::presentation::pages::{ServerDetailPage, detail};

#[model]
struct VoicePage {
    detail: ServerDetailPage,
}

#[loader("/servers/[id]/voice", guard = signed_in)]
async fn voice(ctx: Ctx) -> Result<VoicePage> {
    Ok(VoicePage { detail: detail(&ctx, Capability::ServerView).await? })
}
