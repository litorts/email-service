use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::error::ApiError;
use crate::models::ApiClient;
use crate::schemas::util::key_ok;

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct ApiClientCreate {
    pub name: String,
    #[serde(default)]
    pub allowed_sender_keys: Vec<String>,
    pub monthly_limit: Option<i32>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl ApiClientCreate {
    pub fn validate(&mut self) -> Result<(), ApiError> {
        self.name = self.name.to_lowercase().trim().to_string();
        if !key_ok(&self.name) {
            return Err(ApiError::unprocessable("name inválido"));
        }
        if let Some(limit) = self.monthly_limit {
            if limit < 1 {
                return Err(ApiError::unprocessable("monthly_limit inválido"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct ApiClientUpdate {
    pub enabled: Option<bool>,
    pub allowed_sender_keys: Option<Vec<String>>,
    pub monthly_limit: Option<i32>,
    #[serde(default)]
    pub clear_monthly_limit: bool,
}

#[derive(Debug, Serialize)]
pub struct ApiClientResponse {
    pub id: i64,
    pub name: String,
    pub key_prefix: String,
    pub enabled: bool,
    pub allowed_sender_keys: Vec<String>,
    pub monthly_limit: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub last_used_at: Option<NaiveDateTime>,
}

impl ApiClientResponse {
    pub fn from_client(c: ApiClient, allowed: Vec<String>) -> Self {
        Self {
            id: c.id,
            name: c.name,
            key_prefix: c.key_prefix,
            enabled: c.enabled,
            allowed_sender_keys: allowed,
            monthly_limit: c.monthly_limit,
            created_at: c.created_at,
            updated_at: c.updated_at,
            last_used_at: c.last_used_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ApiClientCreatedResponse {
    #[serde(flatten)]
    pub client: ApiClientResponse,
    pub api_key: String,
}

#[derive(Debug, Serialize)]
pub struct UsageRow {
    pub client: String,
    pub status: String,
    pub total: i64,
}
