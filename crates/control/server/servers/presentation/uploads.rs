//! Files a browser sends in parts, since one request holds 8 MiB: every tab with files of a server uses these.

use voltrs::prelude::*;

use super::access::{audit, server_for};
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::application::{clean_name, clean_path, join};

#[model]
pub struct FilePart {
    /// The server.
    pub id: String,
    /// 32 hexadecimal digits the browser made up for this upload.
    pub upload: String,
    /// Bytes sent before this part.
    pub offset: u64,
    pub file: File,
}

#[model]
pub struct FileUpload {
    pub id: String,
    pub upload: String,
}

#[model]
pub struct FinishUpload {
    pub id: String,
    pub upload: String,
    /// The folder it goes into.
    pub folder: String,
    pub name: String,
}

#[action(guard = signed_in)]
async fn upload_part(ctx: Ctx, input: FilePart) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerFiles).await?;
    let machines = &ctx.state::<Machines>().service;
    let content = input.file.bytes.to_vec();
    ctx.state::<Servers>().service.append_upload(&server, machines, &input.upload, input.offset, content).await?;
    Ok(Notice { message: "Uploaded.".into() })
}

#[action(guard = signed_in)]
async fn discard_upload(ctx: Ctx, input: FileUpload) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerFiles).await?;
    ctx.state::<Servers>().service.discard_upload(&server, &ctx.state::<Machines>().service, &input.upload).await?;
    Ok(Notice { message: "Deleted.".into() })
}

/// Puts an upload whose parts are all there into a folder of the server, in place of a file of the same name.
#[action(guard = signed_in)]
async fn finish_upload(ctx: Ctx, input: FinishUpload) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerFiles).await?;
    let path = join(&clean_path(&input.folder)?, &clean_name("file", &input.name)?);
    let machines = &ctx.state::<Machines>().service;
    ctx.state::<Servers>().service.place_upload(&server, machines, &input.upload, &path).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &path);
    Ok(Notice { message: "Uploaded.".into() })
}
