use chrono::NaiveDateTime;
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct Sender {
    pub id: i64,
    pub key: String,
    pub label: String,
    pub smtp_host: String,
    pub smtp_port: i32,
    pub use_tls: bool,
    pub use_ssl: bool,
    pub username: String,
    pub password_encrypted: String,
    pub from_email: String,
    pub from_name: String,
    pub is_default: bool,
    pub enabled: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, FromRow)]
pub struct ApiClient {
    pub id: i64,
    pub name: String,
    pub key_prefix: String,
    pub key_hash: String,
    pub enabled: bool,
    pub allowed_sender_keys: String,
    pub monthly_limit: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub last_used_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct EmailTemplate {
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

#[derive(Debug, Clone, FromRow)]
pub struct EmailEvent {
    pub id: i64,
    pub api_client_id: i64,
    pub sender_id: Option<i64>,
    pub sender_key: String,
    pub template_key: Option<String>,
    pub to_count: i32,
    pub cc_count: i32,
    pub bcc_count: i32,
    pub recipient_total: i32,
    pub status: String,
    pub payload_json: Option<String>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub next_attempt_at: Option<NaiveDateTime>,
    pub message_id: Option<String>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub created_at: NaiveDateTime,
    pub sent_at: Option<NaiveDateTime>,
}
