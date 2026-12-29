#![forbid(unsafe_code)]

pub mod api;
pub mod config;
pub mod crypto;
pub mod db;
pub mod error;
pub mod mailer;
pub mod models;
pub mod schemas;
pub mod security;
pub mod services;
pub mod store;
pub mod template_engine;

use std::sync::Arc;

use crate::config::Settings;
use crate::db::Db;

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub db: Db,
}
