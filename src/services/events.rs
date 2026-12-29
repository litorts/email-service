use crate::error::ApiError;
use crate::models::EmailEvent;
use crate::store::{self, utcnow};
use crate::AppState;

pub async fn get_event(state: &AppState, event_id: i64) -> Result<EmailEvent, ApiError> {
    store::get_event(&state.db, event_id)
        .await?
        .ok_or_else(|| ApiError::not_found("evento no encontrado"))
}

pub async fn retry(state: &AppState, event_id: i64) -> Result<EmailEvent, ApiError> {
    let mut event = get_event(state, event_id).await?;
    if !matches!(event.status.as_str(), "manual" | "failed" | "queued") {
        return Err(ApiError::conflict(format!(
            "no se puede reintentar evento en estado {}",
            event.status
        )));
    }
    if event.payload_json.as_ref().is_none_or(|s| s.is_empty()) {
        return Err(ApiError::bad_request(
            "evento sin payload; no se puede reintentar",
        ));
    }
    event.status = "queued".into();
    event.attempts = 0;
    event.next_attempt_at = Some(utcnow());
    event.error_code = None;
    event.error_message = None;
    store::save_event(&state.db, &event).await?;
    Ok(event)
}

pub async fn discard(state: &AppState, event_id: i64) -> Result<EmailEvent, ApiError> {
    let mut event = get_event(state, event_id).await?;
    if !matches!(event.status.as_str(), "manual" | "queued") {
        return Err(ApiError::conflict(format!(
            "no se puede descartar evento en estado {}",
            event.status
        )));
    }
    event.status = "failed".into();
    event.next_attempt_at = None;
    if event.error_message.as_ref().is_none_or(|s| s.is_empty()) {
        event.error_message = Some("descartado manualmente".into());
    }
    store::save_event(&state.db, &event).await?;
    Ok(event)
}
