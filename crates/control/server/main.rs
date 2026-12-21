//! Server entry: connects the database and cache, runs migrations, then serves the app.

mod access;
mod app;
mod auth;
mod bridges;
mod cache;
mod clouds;
mod config;
mod console;
mod crashes;
mod db;
mod domains;
mod games;
mod lifecycle;
mod machines;
mod mail;
mod mcp;
mod modules;
mod overview;
mod plugins;
mod servers;
mod storage;

fn main() {
    app::Bootstrap::new(modules::modules()).run();
}
