//! The feature modules of this app. Templates built on this one replace this file to add theirs.

use crate::app::Module;

/// Every module, in the order their migrations and start hooks run.
pub fn modules() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(crate::auth::AuthModule),
        Box::new(crate::access::AccessModule),
        Box::new(crate::art::ArtModule),
        Box::new(crate::games::GamesModule),
        Box::new(crate::servers::ServersModule),
        Box::new(crate::heads::HeadsModule),
        Box::new(crate::machines::MachinesModule),
        Box::new(crate::crashes::CrashesModule),
        Box::new(crate::curseforge::CurseForgeModule),
        Box::new(crate::moves::MovesModule),
        Box::new(crate::plugins::PluginsModule),
        Box::new(crate::saves::SavesModule),
        Box::new(crate::packs::PacksModule),
        Box::new(crate::voice::VoiceModule),
        Box::new(crate::lifecycle::LifecycleModule),
        Box::new(crate::room::RoomModule),
        Box::new(crate::storage::StorageModule),
        Box::new(crate::domains::DomainsModule),
        Box::new(crate::bridges::BridgesModule),
        Box::new(crate::notifications::NotificationsModule),
        Box::new(crate::launcher::LauncherModule),
        // Last to start of those that work on servers: it finishes what they were doing.
        Box::new(crate::jobs::JobsModule),
        Box::new(crate::connections::ConnectionsModule),
        Box::new(crate::mcp::McpModule),
        Box::new(crate::setup::SetupModule),
    ]
}
