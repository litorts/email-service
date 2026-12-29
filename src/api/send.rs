use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::Value;

use crate::error::ApiError;
use crate::schemas::{SendMailRequest, SendMailResponse};
use crate::security::{require_api_client, ClientIp};
use crate::services::send;
use crate::AppState;

pub async fn send_mail(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(body): Json<SendMailRequest>,
) -> Result<(StatusCode, Json<SendMailResponse>), ApiError> {
    let client = require_api_client(&state, &headers, ip).await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(send::enqueue(&state, client, body).await?),
    ))
}

pub async fn send_mail_compat(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<SendMailResponse>), ApiError> {
    let client = require_api_client(&state, &headers, ip).await?;
    let mail = send::compat_to_send(&body);
    Ok((
        StatusCode::ACCEPTED,
        Json(send::enqueue(&state, client, mail).await?),
    ))
}
