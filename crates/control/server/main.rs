//! Server entry: connects the database and cache, runs migrations, then serves the app.

mod access;
mod app;
mod art;
mod auth;
mod bridges;
mod cache;
mod clouds;
mod config;
mod connections;
mod crashes;
#[allow(dead_code)] // the maps catalogue uses the rest of it
mod curseforge;
mod db;
mod domains;
mod games;
mod heads;
mod jobs;
mod launcher;
mod lifecycle;
mod machines;
mod mail;
mod mcp;
mod modules;
mod moves;
mod notifications;
mod overview;
mod packs;
mod plugins;
mod room;
mod saves;
mod servers;
mod setup;
mod storage;
mod voice;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(command) = setup::command::Command::parse(&args) {
        std::process::exit(command.run());
    }
    app::Bootstrap::new(modules::modules()).run();
}
