mod api_keys;
mod events;
mod send;
mod senders;
mod templates;

use axum::routing::{get, post};
use axum::Router;

use crate::schemas::HealthResponse;
use crate::AppState;
use axum::extract::State;
use axum::Json;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/send", post(send::send_mail))
        .route("/v1/messages", post(send::send_mail_compat))
        .route("/v1/events", get(events::list_events))
        .route("/v1/events/{event_id}", get(events::get_event))
        .route("/v1/events/{event_id}/retry", post(events::retry_event))
        .route("/v1/events/{event_id}/discard", post(events::discard_event))
        .route(
            "/v1/senders",
            get(senders::list_senders).post(senders::create_sender),
        )
        .route(
            "/v1/senders/{key}",
            get(senders::get_sender)
                .patch(senders::patch_sender)
                .delete(senders::remove_sender),
        )
        .route(
            "/v1/api-keys",
            get(api_keys::list_api_keys).post(api_keys::create_api_key),
        )
        .route(
            "/v1/api-keys/{name}",
            axum::routing::patch(api_keys::patch_api_key).delete(api_keys::delete_api_key),
        )
        .route("/v1/usage/summary", get(api_keys::usage_summary))
        .route(
            "/v1/templates",
            get(templates::list_templates).post(templates::create_template),
        )
        .route(
            "/v1/templates/{key}",
            get(templates::get_template)
                .patch(templates::patch_template)
                .delete(templates::remove_template),
        )
        .route(
            "/v1/templates/{key}/preview",
            post(templates::preview_template),
        )
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".into(),
        service: state.settings.app_name.clone(),
    })
}
