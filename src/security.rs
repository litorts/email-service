use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::HeaderMap;

use crate::config::ip_in_cidrs;
use crate::crypto::hash_api_key;
use crate::error::ApiError;
use crate::models::ApiClient;
use crate::schemas::parse_allowed_keys;
use crate::store;
use crate::AppState;
use subtle::ConstantTimeEq;

fn token_eq(got: &str, expected: &str) -> bool {
    got.as_bytes().ct_eq(expected.as_bytes()).into()
}

pub fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

pub fn require_trusted_ip(state: &AppState, ip: IpAddr) -> Result<(), ApiError> {
    if ip_in_cidrs(ip, &state.settings.trusted_networks()) {
        Ok(())
    } else {
        Err(ApiError::forbidden(
            "origen no permitido (solo red interna)",
        ))
    }
}

pub fn require_internal(state: &AppState, headers: &HeaderMap, ip: IpAddr) -> Result<(), ApiError> {
    require_trusted_ip(state, ip)?;
    match header(headers, "x-internal-token") {
        Some(token) if token_eq(token, &state.settings.internal_api_token) => Ok(()),
        _ => Err(ApiError::unauthorized("token interno inválido")),
    }
}

pub async fn require_api_client(
    state: &AppState,
    headers: &HeaderMap,
    ip: IpAddr,
) -> Result<ApiClient, ApiError> {
    require_trusted_ip(state, ip)?;
    if let Some(token) = header(headers, "x-internal-token") {
        if !token_eq(token, &state.settings.internal_api_token) {
            return Err(ApiError::unauthorized("token interno inválido"));
        }
    }
    let raw = header(headers, "x-api-key")
        .or_else(|| header(headers, "x-platform-api-key"))
        .unwrap_or("")
        .trim();
    if raw.is_empty() {
        return Err(ApiError::unauthorized("falta X-Api-Key"));
    }
    if !raw.starts_with("cbmail_live_") {
        return Err(ApiError::unauthorized("API key inválida"));
    }
    let hash = hash_api_key(&state.settings.email_encryption_key, raw);
    let client = store::get_client_by_hash(&state.db, &hash)
        .await?
        .ok_or_else(|| ApiError::unauthorized("API key inválida"))?;
    if !client.enabled {
        return Err(ApiError::forbidden(format!(
            "API key '{}' deshabilitada",
            client.name
        )));
    }
    if let Some(limit) = client.monthly_limit {
        let used = store::count_monthly_sends(&state.db, client.id).await?;
        if used >= i64::from(limit) {
            return Err(ApiError::forbidden(format!(
                "límite mensual alcanzado para '{}' ({used}/{limit})",
                client.name
            )));
        }
    }
    Ok(client)
}

pub fn ensure_sender_allowed(client: &ApiClient, sender_key: &str) -> Result<(), ApiError> {
    let allowed = parse_allowed_keys(&client.allowed_sender_keys);
    if !allowed.is_empty() && !allowed.iter().any(|k| k == &sender_key.to_lowercase()) {
        return Err(ApiError::forbidden(format!(
            "sender '{sender_key}' no permitido para '{}'",
            client.name
        )));
    }
    Ok(())
}

pub struct ClientIp(pub IpAddr);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| ClientIp(c.0.ip()))
            .ok_or_else(|| ApiError::forbidden("origen no permitido (solo red interna)"))
    }
}
