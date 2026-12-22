//! Archives a browser sends in parts, since one request holds 8 MiB, and their import.

use voltrs::prelude::*;

use super::actions::{files_of, service, switcher};
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::machines::domain::ConsoleEvent;
use crate::saves::application::{ArchiveSource, Import, Label, SaveJob, upload_path};
use crate::servers::application::MAX_UPLOAD;
use crate::servers::presentation::access::audit;

#[model]
pub struct SavePart {
    pub id: String,
    /// 32 hexadecimal digits the browser made up for this upload.
    pub upload: String,
    /// Bytes sent before this part.
    pub offset: u64,
    pub file: File,
}

#[model]
pub struct SaveUpload {
    pub id: String,
    pub upload: String,
}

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

#[action(guard = signed_in)]
async fn upload_save_part(ctx: Ctx, input: SavePart) -> Result<Notice> {
    let server = files_of(&ctx, &input.id).await?;
    if input.file.bytes.len() > MAX_UPLOAD {
        return Err(Error::bad_request("The file is too large."));
    }
    service(&ctx).upload(&server, &input.upload, input.offset, input.file.bytes.to_vec()).await?;
    Ok(Notice { message: "Uploaded.".into() })
}

#[action(guard = signed_in)]
async fn discard_save_upload(ctx: Ctx, input: SaveUpload) -> Result<Notice> {
    let server = files_of(&ctx, &input.id).await?;
    service(&ctx).discard(&server, &input.upload).await?;
    Ok(Notice { message: "Deleted.".into() })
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
