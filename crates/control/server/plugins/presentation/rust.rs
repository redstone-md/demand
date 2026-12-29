//! What only Rust plugins have in the panel: their settings, their permissions, and the choice of a framework.

use std::collections::BTreeMap;

use voltrs::prelude::*;

use super::installed::{PluginFile, PluginServer};
use super::page::{Place, place_of};
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::plugins::Plugins;
use crate::plugins::application::{Group, Live, SettingsEdit};
use crate::plugins::domain::{FRAMEWORK, SettingChange, SettingField, framework};
use crate::servers::Servers;
use crate::servers::application::owner_editable;
use crate::servers::presentation::access::{audit, server_for};

const NOT_RUST: &str = "Only plugins of Rust servers have this.";

#[model]
pub struct PluginSettings {
    pub path: String,
    /// `None` until the plugin has written the file.
    pub text: Option<String>,
    /// Send it back with a change: it tells whether the file is still the one loaded.
    pub hash: String,
    /// `None` when only the text can be edited.
    pub fields: Option<Vec<SettingField>>,
}

/// Either `text`, the whole file, or `changes` to single values.
#[model]
pub struct SavePluginSettings {
    pub id: String,
    pub file: String,
    pub hash: String,
    #[serde(default)]
    pub changes: Vec<SettingChange>,
    pub text: Option<String>,
}

#[model]
pub struct PermissionGroup {
    /// `default` is every player, `admin` the server's admins.
    pub name: String,
    /// Everything the group is granted, of any plugin.
    pub permissions: Vec<String>,
}

#[model]
pub struct PluginPermissions {
    pub groups: Vec<PermissionGroup>,
}

#[model]
pub struct SetPluginPermission {
    pub id: String,
    pub file: String,
    /// `default` or `admin`.
    pub group: String,
    pub permission: String,
    pub allowed: bool,
}

#[model]
pub struct SetFramework {
    pub id: String,
    /// `oxide`, `carbon` or `vanilla`.
    pub framework: String,
}

#[action(guard = signed_in)]
async fn read_plugin_settings(ctx: Ctx, input: PluginFile) -> Result<PluginSettings> {
    let place = rust(&ctx, &input.id).await?;
    let machines = &ctx.state::<Machines>().service;
    let file = ctx.state::<Plugins>().service.read_settings(&place.target, machines, &input.file).await?;
    Ok(PluginSettings { path: file.path, text: file.text, hash: file.hash, fields: file.fields })
}

#[action(guard = signed_in)]
async fn save_plugin_settings(ctx: Ctx, input: SavePluginSettings) -> Result<Notice> {
    let place = rust(&ctx, &input.id).await?;
    let machines = &ctx.state::<Machines>().service;
    let edit = input.text.map_or(SettingsEdit::Values(input.changes), SettingsEdit::Text);
    ctx.state::<Plugins>().service.save_settings(&place.target, machines, &input.file, &input.hash, edit).await?;
    // The file is saved, so this is no failure to save.
    let untold = |_| Notice { message: "Saved, but the game could not be told. Load the plugin again.".into() };
    Ok(place.applied(&ctx, &input.file, Live::Reload).await.unwrap_or_else(untold))
}

/// Loads a plugin anew in the running game, such as after it failed to load.
#[action(guard = signed_in)]
async fn reload_plugin(ctx: Ctx, input: PluginFile) -> Result<Notice> {
    let place = rust(&ctx, &input.id).await?;
    place.applied(&ctx, &input.file, Live::Reload).await
}

/// Asks the running game, so it takes a moment.
#[action(guard = signed_in)]
async fn read_plugin_permissions(ctx: Ctx, input: PluginServer) -> Result<PluginPermissions> {
    let place = rust(&ctx, &input.id).await?;
    let groups = place.framework(&ctx).groups().await?;
    let view = |group: Group| PermissionGroup { name: group.name.into(), permissions: group.permissions };
    Ok(PluginPermissions { groups: groups.into_iter().map(view).collect() })
}

#[action(guard = signed_in)]
async fn set_plugin_permission(ctx: Ctx, input: SetPluginPermission) -> Result<Notice> {
    let place = rust(&ctx, &input.id).await?;
    place.framework(&ctx).permit(&input.file, &input.group, &input.permission, input.allowed).await?;
    Ok(Notice { message: "Saved.".into() })
}

/// Chooses what loads the plugins of a Rust server; it is installed at the next start.
#[action(guard = signed_in)]
async fn set_framework(ctx: Ctx, input: SetFramework) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    if framework(&server).is_none() {
        return Err(Error::bad_request(NOT_RUST));
    }
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    if !egg.iter().flat_map(|egg| &egg.variables).any(|variable| variable.env == FRAMEWORK && owner_editable(variable))
    {
        return Err(Error::bad_request("The template of this server does not let its framework be changed."));
    }
    // The form takes a missing field for an emptied one.
    let mut fields: BTreeMap<String, String> =
        server.variables.iter().map(|variable| (format!("var.{}", variable.env), variable.value.clone())).collect();
    fields.insert(format!("var.{FRAMEWORK}"), input.framework);
    let server = ctx.state::<Servers>().service.update_variables(server, egg.as_ref(), &fields).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "variables");
    for tab in ["", "/game", "/plugins"] {
        ctx.revalidate_path(&format!("/servers/{}{tab}", server.id));
    }
    Ok(Notice { message: "Saved; restart the server to apply.".into() })
}

async fn rust(ctx: &Ctx, id: &str) -> Result<Place> {
    let place = place_of(ctx, id).await?;
    if place.target.platform.software.is_rust() { Ok(place) } else { Err(Error::bad_request(NOT_RUST)) }
}
