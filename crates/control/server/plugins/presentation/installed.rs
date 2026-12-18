//! Actions on the installed jars: the list, installs and their jobs, enable and disable, remove, upload.
//! Owners and admins of a server may use all of them.

use voltrs::prelude::*;

use super::page::target_of;
use super::views::InstalledView;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::machines::Machines;
use crate::plugins::Plugins;
use crate::plugins::application::{InstallRequest, PluginJob};
use crate::servers::application::MAX_UPLOAD;

#[model]
pub struct PluginServer {
    pub id: String,
}

#[model]
pub struct InstallPlugin {
    pub id: String,
    /// Project id or slug.
    pub project: String,
    pub version: Option<String>,
    #[serde(default = "yes")]
    pub dependencies: bool,
}

fn yes() -> bool {
    true
}

#[model]
pub struct PluginFile {
    pub id: String,
    pub file: String,
}

#[model]
pub struct TogglePlugin {
    pub id: String,
    pub file: String,
    pub enabled: bool,
}

#[model]
pub struct UploadPlugin {
    pub id: String,
    pub file: File,
}

#[model]
pub struct PluginJobs {
    pub jobs: Vec<PluginJob>,
}

#[action(guard = signed_in)]
async fn list_plugins(ctx: Ctx, input: PluginServer) -> Result<InstalledView> {
    let target = target_of(&ctx, &input.id).await?;
    let list = ctx.state::<Plugins>().service.installed(&target, &ctx.state::<Machines>().service).await?;
    Ok(InstalledView::new(&list, target.folder()))
}

/// Starts an install or update as a background job; the page follows it with `plugin_jobs`.
#[action(guard = signed_in)]
async fn install_plugin(ctx: Ctx, input: InstallPlugin) -> Result<PluginJob> {
    let target = target_of(&ctx, &input.id).await?;
    let project = input.project.trim().to_owned();
    if project.is_empty() {
        return Err(Error::bad_request("Choose a project."));
    }
    let request = InstallRequest {
        project,
        version: input.version.filter(|id| !id.is_empty()),
        dependencies: input.dependencies,
    };
    let service = ctx.state::<Plugins>().service.clone();
    let machines = ctx.state::<Machines>().service.clone();
    let (job, work) = service.install(machines, target, request)?;
    ctx.spawn(work);
    Ok(job)
}

#[action(guard = signed_in)]
async fn plugin_jobs(ctx: Ctx, input: PluginServer) -> Result<PluginJobs> {
    let target = target_of(&ctx, &input.id).await?;
    Ok(PluginJobs { jobs: ctx.state::<Plugins>().service.jobs(&target.server_id) })
}

#[action(guard = signed_in)]
async fn toggle_plugin(ctx: Ctx, input: TogglePlugin) -> Result<Notice> {
    let target = target_of(&ctx, &input.id).await?;
    let machines = &ctx.state::<Machines>().service;
    ctx.state::<Plugins>().service.set_enabled(&target, machines, &input.file, input.enabled).await?;
    Ok(Notice { message: "Saved; restart the server to apply.".into() })
}

#[action(guard = signed_in)]
async fn remove_plugin(ctx: Ctx, input: PluginFile) -> Result<Notice> {
    let target = target_of(&ctx, &input.id).await?;
    ctx.state::<Plugins>().service.remove(&target, &ctx.state::<Machines>().service, &input.file).await?;
    Ok(Notice { message: "Removed.".into() })
}

#[action(guard = signed_in)]
async fn upload_plugin(ctx: Ctx, input: UploadPlugin) -> Result<Notice> {
    let target = target_of(&ctx, &input.id).await?;
    if input.file.bytes.len() > MAX_UPLOAD {
        return Err(Error::bad_request("The file is too large."));
    }
    let content = input.file.bytes.to_vec();
    let machines = &ctx.state::<Machines>().service;
    ctx.state::<Plugins>().service.upload(&target, machines, &input.file.filename, content).await?;
    Ok(Notice { message: "Uploaded.".into() })
}
