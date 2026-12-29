use crate::crypto::generate_api_key;
use crate::error::ApiError;
use crate::models::ApiClient;
use crate::schemas::{
    parse_allowed_keys, serialize_allowed_keys, ApiClientCreate, ApiClientResponse, ApiClientUpdate,
};
use crate::store::{self, utcnow};
use crate::AppState;

pub fn to_response(c: ApiClient) -> ApiClientResponse {
    let allowed = parse_allowed_keys(&c.allowed_sender_keys);
    ApiClientResponse::from_client(c, allowed)
}

pub async fn get_client(state: &AppState, name: &str) -> Result<ApiClient, ApiError> {
    store::get_client_by_name(&state.db, &name.to_lowercase())
        .await?
        .ok_or_else(|| ApiError::not_found(format!("cliente API '{name}' no existe")))
}

pub async fn create_client(
    state: &AppState,
    mut body: ApiClientCreate,
) -> Result<(ApiClient, String), ApiError> {
    body.validate()?;
    if store::get_client_by_name(&state.db, &body.name)
        .await?
        .is_some()
    {
        return Err(ApiError::conflict(format!(
            "cliente API '{}' ya existe",
            body.name
        )));
    }
    let (raw, prefix, hash) = generate_api_key(&state.settings.email_encryption_key);
    let allowed = serialize_allowed_keys(&body.allowed_sender_keys);
    let client = store::insert_client(
        &state.db,
        &body.name,
        &prefix,
        &hash,
        body.enabled,
        &allowed,
        body.monthly_limit,
    )
    .await?;
    Ok((client, raw))
}

pub async fn update_client(
    state: &AppState,
    name: &str,
    body: ApiClientUpdate,
) -> Result<ApiClient, ApiError> {
    let mut client = get_client(state, name).await?;
    if let Some(v) = body.enabled {
        client.enabled = v;
    }
    if let Some(keys) = body.allowed_sender_keys {
        client.allowed_sender_keys = serialize_allowed_keys(&keys);
    }
    if body.clear_monthly_limit {
        client.monthly_limit = None;
    } else if let Some(limit) = body.monthly_limit {
        client.monthly_limit = Some(limit);
    }
    store::save_client(&state.db, &client).await?;
    Ok(client)
}

pub async fn delete_client(state: &AppState, name: &str) -> Result<(), ApiError> {
    let client = get_client(state, name).await?;
    store::delete_client(&state.db, client.id).await?;
    Ok(())
}

pub async fn touch_client(state: &AppState, client: &ApiClient) -> Result<(), ApiError> {
    let mut touched = client.clone();
    touched.last_used_at = Some(utcnow());
    store::save_client(&state.db, &touched).await?;
    Ok(())
}
