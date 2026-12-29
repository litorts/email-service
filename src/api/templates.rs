use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;

use crate::error::ApiError;
use crate::schemas::{
    TemplateCreate, TemplatePreviewRequest, TemplatePreviewResponse, TemplateResponse,
    TemplateUpdate,
};
use crate::security::{require_internal, ClientIp};
use crate::services::templates;
use crate::store;
use crate::AppState;

pub async fn list_templates(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
) -> Result<Json<Vec<TemplateResponse>>, ApiError> {
    require_internal(&state, &headers, ip)?;
    let rows = store::list_templates(&state.db).await?;
    Ok(Json(rows.into_iter().map(TemplateResponse::from).collect()))
}

pub async fn get_template(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Json<TemplateResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(templates::get_template(&state, &key).await?.into()))
}

pub async fn create_template(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(body): Json<TemplateCreate>,
) -> Result<(StatusCode, Json<TemplateResponse>), ApiError> {
    require_internal(&state, &headers, ip)?;
    let t = templates::create_template(&state, body).await?;
    Ok((StatusCode::CREATED, Json(t.into())))
}

pub async fn patch_template(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<TemplateUpdate>,
) -> Result<Json<TemplateResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(
        templates::update_template(&state, &key, body).await?.into(),
    ))
}

pub async fn remove_template(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_internal(&state, &headers, ip)?;
    templates::delete_template(&state, &key).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn preview_template(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<TemplatePreviewRequest>,
) -> Result<Json<TemplatePreviewResponse>, ApiError> {
    require_internal(&state, &headers, ip)?;
    Ok(Json(
        templates::preview(&state, &key, &body.variables).await?,
    ))
}
