use std::collections::HashMap;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::ApiError;
use crate::models::EmailTemplate;
use crate::schemas::util::{body_too_long, key_ok};

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct TemplateCreate {
    pub key: String,
    #[serde(default)]
    pub label: String,
    pub subject: String,
    pub text: Option<String>,
    pub html: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl TemplateCreate {
    pub fn validate(&mut self) -> Result<(), ApiError> {
        self.key = self.key.to_lowercase().trim().to_string();
        if !key_ok(&self.key) {
            return Err(ApiError::unprocessable("key inválida"));
        }
        if self.subject.trim().is_empty() {
            return Err(ApiError::unprocessable("subject obligatorio"));
        }
        let has = self.text.as_ref().is_some_and(|s| !s.is_empty())
            || self.html.as_ref().is_some_and(|s| !s.is_empty());
        if !has {
            return Err(ApiError::unprocessable(
                "el template debe incluir text y/o html",
            ));
        }
        if self.subject.len() > 998 {
            return Err(ApiError::unprocessable("subject demasiado largo"));
        }
        if let Some(msg) = body_too_long(&self.text, &self.html) {
            return Err(ApiError::unprocessable(msg));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct TemplateUpdate {
    pub label: Option<String>,
    pub subject: Option<String>,
    pub text: Option<String>,
    pub html: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct TemplateResponse {
    pub id: i64,
    pub key: String,
    pub label: String,
    pub subject: String,
    pub text: Option<String>,
    pub html: Option<String>,
    pub enabled: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl From<EmailTemplate> for TemplateResponse {
    fn from(t: EmailTemplate) -> Self {
        Self {
            id: t.id,
            key: t.key,
            label: t.label,
            subject: t.subject,
            text: t.text,
            html: t.html,
            enabled: t.enabled,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct TemplatePreviewRequest {
    #[serde(default)]
    pub variables: HashMap<String, Value>,
}

#[derive(Debug, Serialize)]
pub struct TemplatePreviewResponse {
    pub key: String,
    pub subject: String,
    pub text: Option<String>,
    pub html: Option<String>,
}
