use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;

use crate::error::ApiError;
use crate::schemas::{
    ApiClientCreate, ApiClientCreatedResponse, ApiClientResponse, ApiClientUpdate, UsageRow,
};
use crate::security::{require_internal, ClientIp};
use crate::services::api_keys;
use crate::store;
use crate::AppState;

pub async fn list_api_keys(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
) -> Result<Json<Vec<ApiClientResponse>>, ApiError> {
    require_internal(&state, &headers, ip)?;
    let rows = store::list_clients(&state.db).await?;
    Ok(Json(rows.into_iter().map(api_keys::to_response).collect()))
}

pub async fn create_api_key(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(body): Json<ApiClientCreate>,
) -> Result<(StatusCode, Json<ApiClientCreatedResponse>), ApiError> {
    require_internal(&state, &headers, ip)?;
    let (client, raw) = api_keys::create_client(&state, body).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiClientCreatedResponse {
            client: api_keys::to_response(client),
            api_key: raw,
        }),
    ))
}

pub async fn patch_api_key(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(name): Path<String>,
    Json(body): Json<ApiClientUpdate>,
) -> Result<Json<ApiClientResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    let client = api_keys::update_client(&state, &name, body).await?;
    Ok(Json(api_keys::to_response(client)))
}

pub async fn delete_api_key(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_internal(&state, &headers, ip)?;
    api_keys::delete_client(&state, &name).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn usage_summary(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
) -> Result<Json<Vec<UsageRow>>, ApiError> {
    require_internal(&state, &headers, ip)?;
    let rows = store::usage_summary(&state.db).await?;
    Ok(Json(
        rows.into_iter()
            .map(|(client, status, total)| UsageRow {
                client,
                status,
                total,
            })
            .collect(),
    ))
}
