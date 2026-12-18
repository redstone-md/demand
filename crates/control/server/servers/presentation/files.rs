//! The files tab: its loader lists the folder in `?path=`, and actions read, save, upload, create
//! folders, rename and delete through the server's agent.

use demand_protocol::v1::{FileEntry, FileKind};
use voltrs::prelude::*;

use super::pages::{ServerDetailPage, detail};
use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::application::{MAX_TEXT, MAX_UPLOAD, clean_name, clean_path, join};

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FileItemKind {
    File,
    Folder,
    Link,
    Other,
}

#[model]
pub struct FileItem {
    pub name: String,
    pub kind: FileItemKind,
    pub size: u64,
    /// Unix seconds; 0 when unknown.
    pub modified: u64,
}

impl From<FileEntry> for FileItem {
    fn from(entry: FileEntry) -> Self {
        let kind = match entry.kind() {
            FileKind::File => FileItemKind::File,
            FileKind::Folder => FileItemKind::Folder,
            FileKind::Link => FileItemKind::Link,
            FileKind::Other | FileKind::Unspecified => FileItemKind::Other,
        };
        Self { name: entry.name, kind, size: entry.size, modified: entry.modified }
    }
}

/// One folder of the server's files, or why it cannot be shown.
#[model]
pub struct FolderView {
    /// Relative to the data directory; empty for its root.
    pub path: String,
    pub entries: Vec<FileItem>,
    /// Only the first 5000 entries are shown.
    pub truncated: bool,
    pub error: Option<String>,
}

#[model]
struct FilesPage {
    detail: ServerDetailPage,
    folder: FolderView,
    /// The largest file the editor opens and the largest upload, in bytes.
    max_text: u64,
    max_upload: u64,
}

#[model]
#[derive(Default)]
struct FilesQuery {
    path: Option<String>,
}

/// The page's own query string. On a client navigation the loader runs inside the request
/// `/_volt/data?path=<page>?<query>`, and volt.rs 0.0.6 hands it that request unchanged.
fn page_query(ctx: &Ctx) -> String {
    if ctx.path() == "/_volt/data" {
        let target = ctx.query_param("path").unwrap_or_default();
        return target.split_once('?').map(|(_, query)| query.to_owned()).unwrap_or_default();
    }
    ctx.query_string().to_owned()
}

#[loader("/servers/[id]/files", guard = signed_in)]
async fn files(ctx: Ctx) -> Result<FilesPage> {
    let detail = detail(&ctx).await?;
    let query: FilesQuery = voltrs::form::from_bytes(page_query(&ctx).as_bytes()).unwrap_or_default();
    let path = query.path.unwrap_or_default();
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, ctx.param("id").unwrap_or_default()).await?;
    // The page shows without the listing when the machine is offline or refuses the path.
    let folder = match service.list_files(&server, &ctx.state::<Machines>().service, &path).await {
        Ok(folder) => FolderView {
            path: folder.path,
            entries: folder.entries.into_iter().map(FileItem::from).collect(),
            truncated: folder.truncated,
            error: None,
        },
        Err(error) => {
            // A refused path is not shown as the current folder.
            let path = clean_path(&path).unwrap_or_default();
            FolderView { path, entries: Vec::new(), truncated: false, error: Some(error.message().to_owned()) }
        }
    };
    Ok(FilesPage { detail, folder, max_text: MAX_TEXT as u64, max_upload: MAX_UPLOAD as u64 })
}

#[model]
pub struct FilePath {
    pub id: String,
    pub path: String,
}

#[model]
pub struct FileText {
    pub path: String,
    pub content: String,
}

#[model]
pub struct SaveFile {
    pub id: String,
    pub path: String,
    pub content: String,
}

#[model]
pub struct UploadFile {
    pub id: String,
    /// The folder it goes into.
    pub folder: String,
    pub file: File,
}

#[model]
pub struct NewFolder {
    pub id: String,
    pub folder: String,
    pub name: String,
}

#[model]
pub struct RenameEntry {
    pub id: String,
    pub folder: String,
    pub name: String,
    pub to: String,
}

#[action(guard = signed_in)]
async fn read_file(ctx: Ctx, input: FilePath) -> Result<FileText> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    let content = service.read_file(&server, &ctx.state::<Machines>().service, &input.path).await?;
    Ok(FileText { path: input.path, content })
}

#[action(guard = signed_in)]
async fn save_file(ctx: Ctx, input: SaveFile) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    let content = input.content.into_bytes();
    service.write_file(&server, &ctx.state::<Machines>().service, &input.path, content, MAX_TEXT).await?;
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in)]
async fn upload_file(ctx: Ctx, input: UploadFile) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    let name = clean_name("file", &input.file.filename)?;
    let path = join(&input.folder, &name);
    let content = input.file.bytes.to_vec();
    service.write_file(&server, &ctx.state::<Machines>().service, &path, content, MAX_UPLOAD).await?;
    Ok(Notice { message: "Uploaded.".into() })
}

#[action(guard = signed_in)]
async fn make_folder(ctx: Ctx, input: NewFolder) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    service.make_folder(&server, &ctx.state::<Machines>().service, &input.folder, &input.name).await?;
    Ok(Notice { message: "Created.".into() })
}

#[action(guard = signed_in)]
async fn rename_file(ctx: Ctx, input: RenameEntry) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    let machines = &ctx.state::<Machines>().service;
    service.rename_file(&server, machines, &input.folder, &input.name, &input.to).await?;
    Ok(Notice { message: "Renamed.".into() })
}

#[action(guard = signed_in)]
async fn delete_file(ctx: Ctx, input: FilePath) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    service.delete_file(&server, &ctx.state::<Machines>().service, &input.path).await?;
    Ok(Notice { message: "Deleted.".into() })
}
