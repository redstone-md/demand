//! Actions of the cloud pages: connect and remove accounts, create, power and delete machines.

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::clouds::Clouds;
use crate::clouds::application::{AccountDraft, BudgetDraft, CloudService, MachineDraft};

#[model]
pub struct AddCloudAccount {
    pub provider: String,
    pub name: String,
    pub region: String,
    pub key_id: String,
    pub secret: String,
}

#[model]
pub struct CloudAccountId {
    pub id: String,
}

#[model]
pub struct CreateCloudMachine {
    pub account: String,
    pub name: String,
    pub machine_type: String,
    pub disk_gb: String,
}

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CloudPower {
    Start,
    Stop,
}

#[model]
pub struct PowerCloudMachine {
    pub id: String,
    pub action: CloudPower,
}

/// Credits in dollars, empty to forget them, and their expiry as `YYYY-MM-DD`, empty for none.
#[model]
pub struct SetCloudCredits {
    pub account: String,
    pub credits: String,
    pub expires: String,
}

#[model]
pub struct CloudMachineId {
    pub id: String,
}

fn service(ctx: &Ctx) -> Result<std::sync::Arc<CloudService>> {
    ctx.state::<Clouds>().service.clone().ok_or_else(|| Error::internal("Clouds are off on this instance."))
}

#[action(guard = signed_in)]
async fn add_cloud_account(ctx: Ctx, input: AddCloudAccount) -> Result<()> {
    let owner = current_user(&ctx)?;
    let draft = AccountDraft {
        provider: input.provider,
        name: input.name,
        region: input.region,
        key_id: input.key_id,
        secret: input.secret,
    };
    service(&ctx)?.add_account(&owner, draft).await?;
    ctx.revalidate_path("/clouds");
    Err(redirect("/clouds"))
}

#[action(guard = signed_in)]
async fn remove_cloud_account(ctx: Ctx, input: CloudAccountId) -> Result<Notice> {
    let viewer = current_user(&ctx)?;
    let account = service(&ctx)?.remove_account(&viewer, &input.id).await?;
    ctx.revalidate_path("/clouds");
    Ok(Notice { message: format!("{} removed.", account.name) })
}

#[action(guard = signed_in)]
async fn create_cloud_machine(ctx: Ctx, input: CreateCloudMachine) -> Result<()> {
    let owner = current_user(&ctx)?;
    let disk_gb = input
        .disk_gb
        .trim()
        .parse()
        .map_err(|_| Error::validation([("diskGb", "Enter a whole number of GB.".to_owned())]))?;
    let draft = MachineDraft { account_id: input.account, name: input.name, machine_type: input.machine_type, disk_gb };
    service(&ctx)?.create_machine(&owner, draft).await?;
    ctx.revalidate_path("/clouds");
    ctx.revalidate_path("/machines");
    Err(redirect("/clouds"))
}

#[action(guard = signed_in)]
async fn power_cloud_machine(ctx: Ctx, input: PowerCloudMachine) -> Result<Notice> {
    let viewer = current_user(&ctx)?;
    let on = input.action == CloudPower::Start;
    service(&ctx)?.power(&viewer, &input.id, on).await?;
    ctx.revalidate_path("/clouds");
    ctx.revalidate_path(&format!("/machines/{}", input.id));
    Ok(Notice { message: if on { "Starting.".into() } else { "Stopping.".into() } })
}

#[action(guard = signed_in)]
async fn delete_cloud_machine(ctx: Ctx, input: CloudMachineId) -> Result<Notice> {
    let viewer = current_user(&ctx)?;
    service(&ctx)?.delete_machine(&viewer, &input.id).await?;
    ctx.revalidate_path("/clouds");
    ctx.revalidate_path("/machines");
    Ok(Notice { message: "Machine deleted in the cloud.".into() })
}

#[action(guard = signed_in)]
async fn set_cloud_credits(ctx: Ctx, input: SetCloudCredits) -> Result<Notice> {
    let owner = current_user(&ctx)?;
    let draft = BudgetDraft { account_id: input.account, credits: input.credits, expires: input.expires };
    service(&ctx)?.set_budget(&owner, draft).await?;
    ctx.revalidate_path("/clouds");
    Ok(Notice { message: "Credits saved.".into() })
}
