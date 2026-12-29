use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;

use crate::error::ApiError;
use crate::schemas::EmailEventResponse;
use crate::security::{require_internal, ClientIp};
use crate::services::events;
use crate::store;
use crate::AppState;

#[derive(Deserialize)]
pub struct EventQuery {
    status: Option<String>,
    limit: Option<i64>,
}

pub async fn list_events(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Query(q): Query<EventQuery>,
) -> Result<Json<Vec<EmailEventResponse>>, ApiError> {
    require_internal(&state, &headers, ip)?;
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let rows = store::list_events(&state.db, q.status.as_deref(), limit).await?;
    Ok(Json(
        rows.into_iter().map(EmailEventResponse::from).collect(),
    ))
}

pub async fn get_event(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(event_id): Path<i64>,
) -> Result<Json<EmailEventResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(events::get_event(&state, event_id).await?.into()))
}

pub async fn retry_event(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(event_id): Path<i64>,
) -> Result<Json<EmailEventResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(events::retry(&state, event_id).await?.into()))
}

pub async fn discard_event(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(event_id): Path<i64>,
) -> Result<Json<EmailEventResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(events::discard(&state, event_id).await?.into()))
}
