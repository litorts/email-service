use crate::crypto::encrypt_secret;
use crate::error::ApiError;
use crate::models::Sender;
use crate::schemas::{infer_tls_flags, SenderCreate, SenderUpdate};
use crate::store::{self, SenderInsert};
use crate::AppState;

pub async fn resolve_sender(state: &AppState, key: Option<&str>) -> Result<Sender, ApiError> {
    let sender = if let Some(key) = key.filter(|k| !k.is_empty()) {
        store::get_sender(&state.db, &key.to_lowercase())
            .await?
            .ok_or_else(|| ApiError::not_found(format!("sender '{key}' no existe")))?
    } else if let Some(s) = store::default_sender(&state.db).await? {
        s
    } else {
        store::first_enabled_sender(&state.db)
            .await?
            .ok_or_else(|| ApiError::not_found("no hay senders configurados"))?
    };
    if !sender.enabled {
        return Err(ApiError::conflict(format!(
            "sender '{}' está deshabilitado",
            sender.key
        )));
    }
    Ok(sender)
}

pub async fn get_sender(state: &AppState, key: &str) -> Result<Sender, ApiError> {
    store::get_sender(&state.db, &key.to_lowercase())
        .await?
        .ok_or_else(|| ApiError::not_found(format!("sender '{key}' no existe")))
}

pub async fn create_sender(state: &AppState, mut body: SenderCreate) -> Result<Sender, ApiError> {
    body.validate()?;
    if store::get_sender(&state.db, &body.key).await?.is_some() {
        return Err(ApiError::conflict(format!(
            "sender '{}' ya existe",
            body.key
        )));
    }
    let (use_tls, use_ssl) = infer_tls_flags(body.smtp_port, body.use_tls, body.use_ssl);
    if body.is_default {
        store::clear_default(&state.db, None).await?;
    }
    let password_encrypted =
        encrypt_secret(&state.settings, &body.password).map_err(ApiError::bad_request)?;
    Ok(store::insert_sender(
        &state.db,
        &SenderInsert {
            key: body.key,
            label: body.label,
            smtp_host: body.smtp_host,
            smtp_port: body.smtp_port,
            use_tls,
            use_ssl,
            username: body.username,
            password_encrypted,
            from_email: body.from_email,
            from_name: body.from_name,
            is_default: body.is_default,
            enabled: body.enabled,
        },
    )
    .await?)
}

pub async fn update_sender(
    state: &AppState,
    key: &str,
    body: SenderUpdate,
) -> Result<Sender, ApiError> {
    let mut sender = get_sender(state, key).await?;
    let make_default = body.is_default == Some(true);
    apply_update(state, &mut sender, body)?;
    if make_default {
        store::clear_default(&state.db, Some(sender.id)).await?;
        sender.is_default = true;
    }
    store::save_sender(&state.db, &sender).await?;
    get_sender(state, &sender.key).await
}

fn apply_update(state: &AppState, sender: &mut Sender, body: SenderUpdate) -> Result<(), ApiError> {
    if let Some(v) = body.label {
        sender.label = v;
    }
    if let Some(v) = body.smtp_host {
        sender.smtp_host = v;
    }
    if let Some(v) = body.smtp_port {
        sender.smtp_port = v;
    }
    if let Some(v) = body.use_tls {
        sender.use_tls = v;
    }
    if let Some(v) = body.use_ssl {
        sender.use_ssl = v;
    }
    if body.smtp_port.is_some() || body.use_tls.is_some() || body.use_ssl.is_some() {
        let (tls, ssl) =
            infer_tls_flags(sender.smtp_port, Some(sender.use_tls), Some(sender.use_ssl));
        sender.use_tls = tls;
        sender.use_ssl = ssl;
    }
    if let Some(v) = body.username {
        sender.username = v;
    }
    if let Some(v) = body.password.filter(|p| !p.is_empty()) {
        sender.password_encrypted =
            encrypt_secret(&state.settings, &v).map_err(ApiError::bad_request)?;
    }
    if let Some(v) = body.from_email {
        sender.from_email = v;
    }
    if let Some(v) = body.from_name {
        sender.from_name = v;
    }
    if let Some(v) = body.enabled {
        sender.enabled = v;
    }
    if let Some(v) = body.is_default {
        sender.is_default = v;
    }
    Ok(())
}

pub async fn delete_sender(state: &AppState, key: &str) -> Result<(), ApiError> {
    let sender = get_sender(state, key).await?;
    let was_default = sender.is_default;
    store::delete_sender(&state.db, sender.id).await?;
    if was_default {
        if let Some(mut replacement) = store::first_enabled_sender(&state.db).await? {
            replacement.is_default = true;
            store::save_sender(&state.db, &replacement).await?;
        }
    }
    Ok(())
}
