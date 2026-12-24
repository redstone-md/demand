//! An `.mrpack` a browser sends in parts, since one request holds 8 MiB, and what it turns out to be.

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::auth::presentation::limits::RateLimit;
use crate::packs::Packs;
use crate::servers::application::MAX_UPLOAD;

/// Packs one address may finish uploading in an hour.
const FINISHED: RateLimit = RateLimit::new("pack-upload", 20, 3600);

#[model]
pub struct PackPart {
    /// 32 hexadecimal digits the caller made up for this upload.
    pub upload: String,
    /// Bytes sent before this part.
    pub offset: u64,
    pub file: File,
}

#[model]
pub struct PackUpload {
    pub upload: String,
}

/// An uploaded pack: a version of the source `file`, whose project is the same id.
#[model]
pub struct UploadedPack {
    pub version: String,
}

#[action(guard = signed_in)]
async fn upload_pack_part(ctx: Ctx, input: PackPart) -> Result<Notice> {
    if input.file.bytes.len() > MAX_UPLOAD {
        return Err(Error::bad_request("The file is too large."));
    }
    let user = current_user(&ctx)?;
    let packs = ctx.state::<Packs>().service();
    packs.append_upload(&user.id, &input.upload, input.offset, &input.file.bytes).await?;
    Ok(Notice { message: "Uploaded.".into() })
}

/// Drops the parts of an upload the viewer gave up.
#[action(guard = signed_in)]
async fn discard_pack_upload(ctx: Ctx, input: PackUpload) -> Result<Notice> {
    ctx.state::<Packs>().service().discard_upload(&current_user(&ctx)?.id, &input.upload).await?;
    Ok(Notice { message: "Deleted.".into() })
}

/// Checks a finished upload and keeps it for a day, or as long as a server uses it.
#[action(guard = signed_in)]
async fn finish_pack_upload(ctx: Ctx, input: PackUpload) -> Result<UploadedPack> {
    FINISHED.check(&ctx).await?;
    let version = ctx.state::<Packs>().service().finish_upload(&current_user(&ctx)?.id, &input.upload).await?;
    Ok(UploadedPack { version })
}
