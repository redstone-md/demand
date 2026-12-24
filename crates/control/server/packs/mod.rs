//! Modpacks: the catalogue of Modrinth and CurseForge packs, servers made from them, and the files their agents
//! install. See `docs/domains/modpacks.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::sync::{Arc, OnceLock};

use voltrs::App;

use crate::app::{Module, Services};
use crate::curseforge::CurseForge;
use crate::machines::Machines;
use crate::plugins::Plugins;
use crate::servers::Servers;
use application::{InstallWatch, PackService};

/// The packs service, registered as one piece of state: `ctx.state::<Packs>()`.
#[derive(Default)]
pub struct Packs {
    service: OnceLock<Arc<PackService>>,
}

impl Packs {
    /// Built when the app starts, from the clients other modules own.
    pub fn service(&self) -> &Arc<PackService> {
        self.service.get().expect("the service is built before the first request")
    }
}

pub struct PacksModule;

#[async_trait::async_trait]
impl Module for PacksModule {
    fn name(&self) -> &'static str {
        "packs"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let (packs, library) = (infrastructure::packs(services), infrastructure::library(services));
        let folder = services.config.packs_dir.clone();
        app.state(Packs::default()).on_start(move |app| {
            let (packs, library, folder) = (packs.clone(), library.clone(), folder.clone());
            async move {
                let service = Arc::new(PackService::new(
                    packs,
                    library,
                    app.state::<Plugins>().service.clone(),
                    app.state::<CurseForge>().service.clone(),
                    infrastructure::ArchiveReader::new(),
                    infrastructure::Uploads::new(folder.into()),
                ));
                app.state::<Servers>().service.set_packs(service.clone());
                app.state::<Machines>().service.share_files(service.clone());
                app.state::<Machines>().service.add_stop_observer(Arc::new(InstallWatch(service.clone())));
                service.tidy_uploads().await;
                let _ = app.state::<Packs>().service.set(service);
                Ok(())
            }
        })
    }
}
