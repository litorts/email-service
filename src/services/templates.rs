use crate::error::ApiError;
use crate::models::EmailTemplate;
use crate::schemas::{TemplateCreate, TemplatePreviewResponse, TemplateUpdate};
use crate::store;
use crate::template_engine::render_template;
use crate::AppState;
use serde_json::Value;
use std::collections::HashMap;

pub async fn get_template(state: &AppState, key: &str) -> Result<EmailTemplate, ApiError> {
    store::get_template(&state.db, &key.to_lowercase())
        .await?
        .ok_or_else(|| ApiError::not_found(format!("template '{key}' no existe")))
}

pub async fn create_template(
    state: &AppState,
    mut body: TemplateCreate,
) -> Result<EmailTemplate, ApiError> {
    body.validate()?;
    if store::get_template(&state.db, &body.key).await?.is_some() {
        return Err(ApiError::conflict(format!(
            "template '{}' ya existe",
            body.key
        )));
    }
    Ok(store::insert_template(
        &state.db,
        &body.key,
        &body.label,
        &body.subject,
        &body.text,
        &body.html,
        body.enabled,
    )
    .await?)
}

pub async fn update_template(
    state: &AppState,
    key: &str,
    body: TemplateUpdate,
) -> Result<EmailTemplate, ApiError> {
    let mut t = get_template(state, key).await?;
    if let Some(v) = body.label {
        t.label = v;
    }
    if let Some(v) = body.subject {
        t.subject = v;
    }
    if body.text.is_some() {
        t.text = body.text;
    }
    if body.html.is_some() {
        t.html = body.html;
    }
    if let Some(v) = body.enabled {
        t.enabled = v;
    }
    store::save_template(&state.db, &t).await?;
    Ok(t)
}

pub async fn delete_template(state: &AppState, key: &str) -> Result<(), ApiError> {
    let t = get_template(state, key).await?;
    store::delete_template(&state.db, t.id).await?;
    Ok(())
}

pub async fn preview(
    state: &AppState,
    key: &str,
    variables: &HashMap<String, Value>,
) -> Result<TemplatePreviewResponse, ApiError> {
    let template = get_template(state, key).await?;
    if !template.enabled {
        return Err(ApiError::bad_request(format!(
            "template '{}' está deshabilitado",
            template.key
        )));
    }
    let subject = render_template(&template.subject, variables).map_err(ApiError::bad_request)?;
    let text = match template.text.as_deref().filter(|s| !s.is_empty()) {
        Some(t) => Some(render_template(t, variables).map_err(ApiError::bad_request)?),
        None => None,
    };
    let html = match template.html.as_deref().filter(|s| !s.is_empty()) {
        Some(h) => Some(render_template(h, variables).map_err(ApiError::bad_request)?),
        None => None,
    };
    Ok(TemplatePreviewResponse {
        key: template.key,
        subject,
        text,
        html,
    })
}

pub async fn render_fields(
    state: &AppState,
    key: &str,
    variables: &HashMap<String, Value>,
    subject_override: Option<String>,
    text_override: Option<String>,
    html_override: Option<String>,
) -> Result<(EmailTemplate, String, Option<String>, Option<String>), ApiError> {
    let template = get_template(state, key).await?;
    if !template.enabled {
        return Err(ApiError::bad_request(format!(
            "template '{}' está deshabilitado",
            template.key
        )));
    }
    let subject = if let Some(s) = subject_override.filter(|s| !s.is_empty()) {
        s
    } else {
        render_template(&template.subject, variables).map_err(ApiError::bad_request)?
    };
    let text = if text_override.is_some() {
        text_override
    } else if let Some(t) = template.text.as_deref().filter(|s| !s.is_empty()) {
        Some(render_template(t, variables).map_err(ApiError::bad_request)?)
    } else {
        None
    };
    let html = if html_override.is_some() {
        html_override
    } else if let Some(h) = template.html.as_deref().filter(|s| !s.is_empty()) {
        Some(render_template(h, variables).map_err(ApiError::bad_request)?)
    } else {
        None
    };
    if text.as_ref().is_none_or(|s| s.is_empty()) && html.as_ref().is_none_or(|s| s.is_empty()) {
        return Err(ApiError::bad_request(
            "el template no produce cuerpo text ni html",
        ));
    }
    Ok((template, subject, text, html))
}
