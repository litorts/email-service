use std::collections::HashMap;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::ApiError;
use crate::models::EmailEvent;
use crate::schemas::util::{body_too_long, looks_like_email};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailAttachment {
    pub filename: String,
    pub content_base64: String,
    #[serde(default = "default_mime")]
    pub mime_type: String,
}

fn default_mime() -> String {
    "application/pdf".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMailRequest {
    pub sender: Option<String>,
    pub template: Option<String>,
    #[serde(default)]
    pub variables: HashMap<String, Value>,
    pub to: Vec<String>,
    #[serde(default)]
    pub cc: Vec<String>,
    #[serde(default)]
    pub bcc: Vec<String>,
    pub subject: Option<String>,
    pub text: Option<String>,
    pub html: Option<String>,
    pub reply_to: Option<String>,
    #[serde(default)]
    pub attachments: Vec<MailAttachment>,
}

impl SendMailRequest {
    pub fn validate(&self) -> Result<(), ApiError> {
        if self.to.is_empty() {
            return Err(ApiError::unprocessable("to es obligatorio"));
        }
        for addr in self.to.iter().chain(self.cc.iter()).chain(self.bcc.iter()) {
            if !looks_like_email(addr) {
                return Err(ApiError::unprocessable(format!("email inválido: {addr}")));
            }
        }
        if let Some(r) = &self.reply_to {
            if !looks_like_email(r) {
                return Err(ApiError::unprocessable("reply_to inválido"));
            }
        }
        let has_body = self.text.as_ref().is_some_and(|s| !s.is_empty())
            || self.html.as_ref().is_some_and(|s| !s.is_empty());
        let has_template = self.template.as_ref().is_some_and(|s| !s.is_empty());
        if !has_body && !has_template {
            return Err(ApiError::unprocessable("debe incluir template o text/html"));
        }
        if !has_template && self.subject.as_ref().is_none_or(|s| s.is_empty()) {
            return Err(ApiError::unprocessable(
                "subject es obligatorio sin template",
            ));
        }
        if let Some(s) = &self.subject {
            if s.len() > 998 {
                return Err(ApiError::unprocessable("subject demasiado largo"));
            }
        }
        if let Some(msg) = body_too_long(&self.text, &self.html) {
            return Err(ApiError::unprocessable(msg));
        }
        for a in &self.attachments {
            if a.filename.is_empty() || a.filename.len() > 255 || a.content_base64.is_empty() {
                return Err(ApiError::unprocessable("adjunto inválido"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct SendMailResponse {
    pub ok: bool,
    pub status: String,
    pub sender_key: String,
    pub client_name: String,
    pub template_key: Option<String>,
    pub message_id: Option<String>,
    pub event_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
}

#[derive(Debug, Serialize)]
pub struct EmailEventResponse {
    pub id: i64,
    pub status: String,
    pub sender_key: String,
    pub template_key: Option<String>,
    pub to_count: i32,
    pub cc_count: i32,
    pub bcc_count: i32,
    pub attempts: i32,
    pub max_attempts: i32,
    pub next_attempt_at: Option<NaiveDateTime>,
    pub message_id: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub created_at: NaiveDateTime,
    pub sent_at: Option<NaiveDateTime>,
}

impl From<EmailEvent> for EmailEventResponse {
    fn from(e: EmailEvent) -> Self {
        Self {
            id: e.id,
            status: e.status,
            sender_key: e.sender_key,
            template_key: e.template_key,
            to_count: e.to_count,
            cc_count: e.cc_count,
            bcc_count: e.bcc_count,
            attempts: e.attempts,
            max_attempts: e.max_attempts,
            next_attempt_at: e.next_attempt_at,
            message_id: e.message_id,
            error_code: e.error_code,
            error_message: e.error_message,
            created_at: e.created_at,
            sent_at: e.sent_at,
        }
    }
}
