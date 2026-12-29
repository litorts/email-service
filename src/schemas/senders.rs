use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::error::ApiError;
use crate::models::Sender;
use crate::schemas::util::{key_ok, looks_like_email};

#[derive(Debug, Deserialize)]
pub struct SenderCreate {
    pub key: String,
    #[serde(default)]
    pub label: String,
    pub smtp_host: String,
    #[serde(default = "default_port")]
    pub smtp_port: i32,
    pub use_tls: Option<bool>,
    pub use_ssl: Option<bool>,
    pub username: String,
    pub password: String,
    pub from_email: String,
    #[serde(default)]
    pub from_name: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_port() -> i32 {
    587
}
fn default_true() -> bool {
    true
}

impl SenderCreate {
    pub fn validate(&mut self) -> Result<(), ApiError> {
        self.key = self.key.to_lowercase().trim().to_string();
        if !key_ok(&self.key) {
            return Err(ApiError::unprocessable("key inválida"));
        }
        if self.smtp_host.trim().is_empty()
            || self.username.trim().is_empty()
            || self.password.is_empty()
        {
            return Err(ApiError::unprocessable("sender incompleto"));
        }
        if !(1..=65535).contains(&self.smtp_port) {
            return Err(ApiError::unprocessable("smtp_port inválido"));
        }
        if !looks_like_email(&self.from_email) {
            return Err(ApiError::unprocessable("from_email inválido"));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct SenderUpdate {
    pub label: Option<String>,
    pub smtp_host: Option<String>,
    pub smtp_port: Option<i32>,
    pub use_tls: Option<bool>,
    pub use_ssl: Option<bool>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub from_email: Option<String>,
    pub from_name: Option<String>,
    pub is_default: Option<bool>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct SenderResponse {
    pub id: i64,
    pub key: String,
    pub label: String,
    pub smtp_host: String,
    pub smtp_port: i32,
    pub use_tls: bool,
    pub use_ssl: bool,
    pub username: String,
    pub from_email: String,
    pub from_name: String,
    pub is_default: bool,
    pub enabled: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl From<Sender> for SenderResponse {
    fn from(s: Sender) -> Self {
        Self {
            id: s.id,
            key: s.key,
            label: s.label,
            smtp_host: s.smtp_host,
            smtp_port: s.smtp_port,
            use_tls: s.use_tls,
            use_ssl: s.use_ssl,
            username: s.username,
            from_email: s.from_email,
            from_name: s.from_name,
            is_default: s.is_default,
            enabled: s.enabled,
            created_at: s.created_at,
            updated_at: s.updated_at,
        }
    }
}
