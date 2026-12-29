#![forbid(unsafe_code)]

use std::net::SocketAddr;
use std::sync::Arc;

use castbar_email_service::api::router;
use castbar_email_service::config::Settings;
use castbar_email_service::db::{create_tables, Db};
use castbar_email_service::services::queue;
use castbar_email_service::AppState;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let settings = Settings::from_env().unwrap_or_else(|e| {
        eprintln!("config: {e}");
        std::process::exit(1);
    });
    let db = Db::connect(&settings.database_url())
        .await
        .unwrap_or_else(|e| {
            eprintln!("db: {e}");
            std::process::exit(1);
        });
    db.ping().await.unwrap_or_else(|e| {
        eprintln!("db ping: {e}");
        std::process::exit(1);
    });
    create_tables(&db).await.unwrap_or_else(|e| {
        eprintln!("migrate: {e}");
        std::process::exit(1);
    });

    let state = AppState {
        settings: Arc::new(settings),
        db: db.clone(),
    };
    let stop = tokio::sync::watch::channel(false);
    let worker = tokio::spawn(queue::run(state.clone(), stop.1.clone()));

    let app = router(state);
    let listener = TcpListener::bind("0.0.0.0:8000").await.expect("bind 8000");
    tracing::info!("castbar-email-service listening on 0.0.0.0:8000");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let _ = tokio::signal::ctrl_c().await;
        let _ = stop.0.send(true);
    })
    .await
    .expect("server");
    let _ = worker.await;
}
