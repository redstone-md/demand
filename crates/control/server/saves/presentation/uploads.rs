//! The import of an archive that `upload_part` put on the server's machine.

use voltrs::prelude::*;

use super::actions::{files_of, service, switcher};
use crate::auth::presentation::guards::signed_in;
use crate::machines::domain::ConsoleEvent;
use crate::saves::application::{ArchiveSource, Import, Label, SaveJob};
use crate::servers::application::upload_path;
use crate::servers::presentation::access::audit;

#[model]
pub struct ImportSave {
    pub id: String,
    pub upload: String,
    /// The uploaded file's name.
    pub file: String,
    /// Empty to take the world's own name.
    #[serde(default)]
    pub name: String,
    /// Switch to it once it is unpacked.
    #[serde(default)]
    pub play: bool,
    #[serde(default)]
    pub restart: bool,
}

/// Turns a finished upload into a save, as a background job; `save_job` follows it.
#[action(guard = signed_in)]
async fn import_save(ctx: Ctx, input: ImportSave) -> Result<SaveJob> {
    let server = files_of(&ctx, &input.id).await?;
    let then = if input.play { Some(switcher(&ctx, &input.id, input.restart).await?) } else { None };
    audit(&ctx, &server, ConsoleEvent::Files, &input.file);
    let import = Import {
        source: ArchiveSource::Upload(upload_path(&input.upload)?),
        label: Label { file: input.file, name: input.name, origin: None },
    };
    service(&ctx).start_import(server, import, then).await
}
