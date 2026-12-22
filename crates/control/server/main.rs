//! Server entry: connects the database and cache, runs migrations, then serves the app.

mod access;
mod app;
mod art;
mod auth;
mod bridges;
mod cache;
mod clouds;
mod config;
mod crashes;
#[allow(dead_code)] // the modules that install modpacks and maps use it
mod curseforge;
mod db;
mod domains;
mod games;
mod heads;
mod lifecycle;
mod machines;
mod mail;
mod mcp;
mod modules;
mod overview;
mod plugins;
mod room;
mod saves;
mod servers;
mod storage;

fn main() {
    app::Bootstrap::new(modules::modules()).run();
}
