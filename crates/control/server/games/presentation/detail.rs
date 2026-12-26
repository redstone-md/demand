//! One egg: what it runs and asks for, a copy of it, and the source editor of eggs that are not built in.

use demand_eggs::Egg;
use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::domain::{Role, User};
use crate::auth::presentation::guards::{admin, current_user, signed_in};
use crate::games::Games;
use crate::games::domain::{EggOrigin, EggSummary, Words};
use crate::games::{COMMON_GUIDE, guide};

#[model]
pub struct EggImage {
    pub label: String,
    pub reference: String,
}

#[model]
pub struct EggCommand {
    pub label: String,
    pub command: String,
}

/// A variable as the egg defines it; hidden ones are listed only for admins.
#[model]
pub struct EggVariable {
    pub label: Words,
    pub env: String,
    pub hint: Option<Words>,
    pub default: String,
    pub rules: Vec<String>,
    pub viewable: bool,
    pub editable: bool,
}

#[model]
pub struct EggDetail {
    pub summary: EggSummary,
    pub about: Words,
    pub images: Vec<EggImage>,
    pub startup: Vec<EggCommand>,
    pub variables: Vec<EggVariable>,
    pub features: Vec<String>,
}

#[model]
struct GamePage {
    viewer: User,
    egg: EggDetail,
    /// Whether the viewer may copy, edit and remove eggs.
    can_manage: bool,
}

#[model]
struct GameEditPage {
    viewer: User,
    egg: EggSummary,
    source: String,
}

#[model]
pub struct DuplicateEgg {
    pub id: String,
}

#[model]
pub struct EditEgg {
    pub id: String,
    pub source: String,
}

impl EggDetail {
    fn new(summary: EggSummary, egg: &Egg, admin: bool) -> Self {
        let guide = guide(&egg.id.to_string());
        Self {
            about: guide.about.clone().unwrap_or_else(|| Words::same(&summary.description)),
            summary,
            images: egg
                .images
                .iter()
                .map(|i| EggImage { label: i.label.clone(), reference: i.reference.clone() })
                .collect(),
            startup: egg
                .startup
                .iter()
                .map(|s| EggCommand { label: s.label.clone(), command: s.command.clone() })
                .collect(),
            variables: egg
                .variables
                .iter()
                .filter(|variable| admin || variable.viewable)
                .map(|variable| (guide.setting(&COMMON_GUIDE, variable), variable))
                .map(|(setting, variable)| EggVariable {
                    label: setting.label,
                    env: variable.env.clone(),
                    hint: setting.hint,
                    // Hidden defaults can be credentials; only admins see them.
                    default: if admin || variable.viewable { variable.default.clone() } else { String::new() },
                    rules: variable.rules.clone(),
                    viewable: variable.viewable,
                    editable: variable.editable,
                })
                .collect(),
            features: egg.features.clone(),
        }
    }
}

#[loader("/games/[id]", guard = signed_in)]
async fn game(ctx: Ctx) -> Result<GamePage> {
    let viewer = current_user(&ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let record = ctx.state::<Games>().catalog.record(&id).await?;
    let egg = Egg::parse(&record.source).map_err(|error| Error::internal(error.to_string()))?;
    let can_manage = viewer.role == Role::Admin;
    Ok(GamePage { egg: EggDetail::new(record.summary, &egg, can_manage), viewer, can_manage })
}

#[loader("/games/[id]/edit", guard = signed_in, guard = admin)]
async fn edit(ctx: Ctx) -> Result<GameEditPage> {
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let record = ctx.state::<Games>().catalog.record(&id).await?;
    if record.summary.origin == EggOrigin::Builtin {
        return Err(redirect(format!("/games/{id}")));
    }
    Ok(GameEditPage { viewer: current_user(&ctx)?, egg: record.summary, source: record.source })
}

#[action(guard = signed_in, guard = admin)]
async fn duplicate_egg(ctx: Ctx, input: DuplicateEgg) -> Result<()> {
    let copy = ctx.state::<Games>().catalog.duplicate(&input.id, &current_user(&ctx)?).await?;
    ctx.revalidate_path("/games");
    Err(redirect(format!("/games/{}/edit", copy.id)))
}

#[action(guard = signed_in, guard = admin)]
async fn edit_egg(ctx: Ctx, input: EditEgg) -> Result<Notice> {
    let egg = ctx
        .state::<Games>()
        .catalog
        .edit(&input.id, &input.source, &current_user(&ctx)?)
        .await
        // A source that does not parse is shown under the editor.
        .map_err(|error| match error.status() {
            StatusCode::BAD_REQUEST => Error::validation([("source", error.message().to_owned())]),
            _ => error,
        })?;
    ctx.revalidate_path("/games");
    ctx.revalidate_path(&format!("/games/{}", egg.id));
    ctx.revalidate_path(&format!("/games/{}/edit", egg.id));
    Ok(Notice { message: format!("Saved {}.", egg.name) })
}
