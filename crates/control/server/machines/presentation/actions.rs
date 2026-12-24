//! Actions of the machine pages: issue and revoke enrolment tokens, offer a machine to automatic placement,
//! remove a machine.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::access::presentation::owners::owner_for;
use crate::app::Notice;
use crate::app::Services;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::machines::Machines;

#[model]
pub struct AddMachine {
    /// The account the machine joins; empty for the viewer's own.
    pub owner: Option<String>,
    pub name: String,
}

/// The command that enrols the machine; its token is not stored, so it is shown only now.
#[model]
pub struct JoinCommand {
    pub message: String,
    /// Installs the agent, joins and starts the service in one line.
    pub install: String,
    pub command: String,
    pub expires_at: i64,
}

#[model]
pub struct RevokeToken {
    pub id: String,
}

#[model]
pub struct SetMachinePlacement {
    pub id: String,
    /// "on" or empty.
    #[serde(default)]
    pub on: String,
}

#[model]
pub struct RemoveMachine {
    pub id: String,
}

#[action(guard = signed_in)]
async fn add_machine(ctx: Ctx, input: AddMachine) -> Result<JoinCommand> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, input.owner.as_deref(), Capability::MachinesManage).await?;
    let issued = ctx.state::<Machines>().service.issue(&owner.id, &input.name).await?;
    ctx.revalidate_path("/machines");
    Ok(JoinCommand {
        message: format!("Run this on {} as root.", issued.token.name),
        install: issued.install_command(&ctx.state::<Services>().config.agent_download_url),
        command: issued.command,
        expires_at: issued.token.expires_at,
    })
}

#[action(guard = signed_in)]
async fn revoke_token(ctx: Ctx, input: RevokeToken) -> Result<Notice> {
    ctx.state::<Machines>().service.revoke_token(&current_actor(&ctx)?, &input.id).await?;
    ctx.revalidate_path("/machines");
    Ok(Notice { message: "Token revoked.".into() })
}

#[action(guard = signed_in)]
async fn set_machine_placement(ctx: Ctx, input: SetMachinePlacement) -> Result<Notice> {
    let on = input.on == "on";
    ctx.state::<Machines>().service.set_auto_placement(&current_actor(&ctx)?, &input.id, on).await?;
    ctx.revalidate_path("/machines");
    ctx.revalidate_path(&format!("/machines/{}", input.id));
    let message = if on { "Offered to automatic placement." } else { "No longer offered to automatic placement." };
    Ok(Notice { message: message.into() })
}

#[action(guard = signed_in)]
async fn remove_machine(ctx: Ctx, input: RemoveMachine) -> Result<()> {
    let machine = ctx.state::<Machines>().service.remove(&current_actor(&ctx)?, &input.id).await?;
    ctx.revalidate_path("/machines");
    ctx.revalidate_path(&format!("/machines/{}", machine.id));
    Err(redirect("/machines"))
}
