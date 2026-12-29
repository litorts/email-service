use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::Request;
use castbar_email_service::config::Settings;
use castbar_email_service::crypto::{encrypt_secret, hash_api_key};
use castbar_email_service::db::{create_tables, Db};
use castbar_email_service::store::{self, SenderInsert};
use castbar_email_service::AppState;
use http_body_util::BodyExt;

pub fn test_settings(db_url: &str) -> Settings {
    Settings {
        app_name: "castbar-email-service".into(),
        debug: true,
        internal_api_token: "tok".into(),
        email_encryption_key: fernet::Fernet::generate_key(),
        database_url_override: db_url.into(),
        mysql_host: "mysql".into(),
        mysql_port: 3306,
        mysql_database: "email_service".into(),
        mysql_user: "email_service".into(),
        mysql_password: "x".into(),
        trusted_cidrs: "127.0.0.0/8".into(),
        smtp_max_retries: 5,
        smtp_retry_base_seconds: 1.0,
        queue_poll_seconds: 20.0,
        queue_batch_size: 5,
    }
}

pub async fn setup() -> (AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let url = format!("sqlite://{}?mode=rwc", path.display());
    let settings = test_settings(&url);
    let db = Db::connect(&url).await.unwrap();
    create_tables(&db).await.unwrap();
    let state = AppState {
        settings: Arc::new(settings),
        db,
    };
    let password = encrypt_secret(&state.settings, "smtp-secret").unwrap();
    store::insert_sender(
        &state.db,
        &SenderInsert {
            key: "castbar".into(),
            label: "Castbar".into(),
            smtp_host: "127.0.0.1".into(),
            smtp_port: 1,
            use_tls: false,
            use_ssl: false,
            username: "u".into(),
            password_encrypted: password,
            from_email: "noreply@example.com".into(),
            from_name: "Castbar".into(),
            is_default: true,
            enabled: true,
        },
    )
    .await
    .unwrap();
    let raw = "cbmail_live_testdropinparity0001";
    let hash = hash_api_key(&state.settings.email_encryption_key, raw);
    store::insert_client(&state.db, "tupegapp", "cbmail_live", &hash, true, "", None)
        .await
        .unwrap();
    (state, raw.to_string(), dir)
}

pub fn with_ip(mut req: Request<Body>) -> Request<Body> {
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 9))));
    req
}

pub fn with_untrusted_ip(mut req: Request<Body>) -> Request<Body> {
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([8, 8, 8, 8], 9))));
    req
}

pub async fn json_body(res: axum::response::Response) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(serde_json::json!({}))
}
