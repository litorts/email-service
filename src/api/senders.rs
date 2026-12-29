use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;

use crate::error::ApiError;
use crate::schemas::{SenderCreate, SenderResponse, SenderUpdate};
use crate::security::{require_internal, ClientIp};
use crate::services::senders;
use crate::store;
use crate::AppState;

pub async fn list_senders(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
) -> Result<Json<Vec<SenderResponse>>, ApiError> {
    require_internal(&state, &headers, ip)?;
    let rows = store::list_senders(&state.db).await?;
    Ok(Json(rows.into_iter().map(SenderResponse::from).collect()))
}

pub async fn get_sender(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Json<SenderResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(senders::get_sender(&state, &key).await?.into()))
}

pub async fn create_sender(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(body): Json<SenderCreate>,
) -> Result<(StatusCode, Json<SenderResponse>), ApiError> {
    require_internal(&state, &headers, ip)?;
    let sender = senders::create_sender(&state, body).await?;
    Ok((StatusCode::CREATED, Json(sender.into())))
}

pub async fn patch_sender(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<SenderUpdate>,
) -> Result<Json<SenderResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(
        senders::update_sender(&state, &key, body).await?.into(),
    ))
}

pub async fn remove_sender(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_internal(&state, &headers, ip)?;
    senders::delete_sender(&state, &key).await?;
    Ok(StatusCode::NO_CONTENT)
}
