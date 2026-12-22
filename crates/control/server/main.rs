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
mod servers;
mod storage;

fn main() {
    app::Bootstrap::new(modules::modules()).run();
}
