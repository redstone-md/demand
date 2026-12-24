//! Changing what a server runs as a whole: its egg, image and variables.

use std::collections::BTreeMap;

use demand_eggs::Egg;
use voltrs::{Error, Result};

use super::{MAX_MEMORY_MB, ServerService, settings, variable_field};
use crate::app::now;
use crate::servers::domain::{Server, SettingsPart};

/// The `var.<ENV>` fields for every variable of `egg`: its default, or the value of the last of `values` that
/// names it.
pub fn software_fields(egg: &Egg, values: &[&BTreeMap<String, String>]) -> BTreeMap<String, String> {
    let value = |env: &String| values.iter().rev().find_map(|values| values.get(env)).cloned();
    let field = |variable: &demand_eggs::Variable| {
        (variable_field(&variable.env), value(&variable.env).unwrap_or_else(|| variable.default.clone()))
    };
    egg.variables.iter().map(field).collect()
}

impl ServerService {
    /// Moves the server to `egg` and `image` with `variables` set; its other variables keep their value where
    /// the new egg has them too. It gets at least `memory_mb`, if set.
    pub async fn change_software(
        &self,
        server: Server,
        egg: &Egg,
        image: String,
        variables: &BTreeMap<String, String>,
        memory_mb: Option<u32>,
    ) -> Result<Server> {
        if !egg.images.iter().any(|offered| offered.reference == image) {
            return Err(Error::validation([("image", "Choose one of the egg's images")]));
        }
        let kept: BTreeMap<_, _> =
            server.variables.iter().map(|variable| (variable.env.clone(), variable.value.clone())).collect();
        let fields = software_fields(egg, &[&kept, variables]);
        let variables = settings::settle_variables(egg, &fields, &server.variables)?;
        let server = Server {
            egg_id: egg.id.to_string(),
            egg_name: egg.name.clone(),
            image,
            memory_mb: server.memory_mb.max(memory_mb.unwrap_or_default().min(MAX_MEMORY_MB)),
            variables,
            updated_at: now(),
            ..server
        };
        self.servers.update(&server, SettingsPart::Software).await?;
        Ok(server)
    }
}
