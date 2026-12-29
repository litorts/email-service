use serde_json::Value;

use crate::error::ApiError;
use crate::models::ApiClient;
use crate::schemas::{MailAttachment, SendMailRequest, SendMailResponse};
use crate::security::ensure_sender_allowed;
use crate::services::{api_keys, senders, templates};
use crate::store::{self, utcnow, EventInsert};
use crate::AppState;

pub async fn enqueue(
    state: &AppState,
    api_client: ApiClient,
    body: SendMailRequest,
) -> Result<SendMailResponse, ApiError> {
    body.validate()?;
    let sender = senders::resolve_sender(state, body.sender.as_deref()).await?;
    ensure_sender_allowed(&api_client, &sender.key)?;
    let (mut payload, template_key) = resolve_send_request(state, body).await?;
    payload.sender = Some(sender.key.clone());
    let payload_json = serde_json::to_string(&payload)
        .map_err(|_| ApiError::bad_request("no se pudo serializar el payload"))?;
    let event = store::insert_event(
        &state.db,
        &EventInsert {
            api_client_id: api_client.id,
            sender_id: Some(sender.id),
            sender_key: sender.key.clone(),
            template_key: template_key.clone(),
            to_count: payload.to.len() as i32,
            cc_count: payload.cc.len() as i32,
            bcc_count: payload.bcc.len() as i32,
            recipient_total: (payload.to.len() + payload.cc.len() + payload.bcc.len()) as i32,
            payload_json,
            max_attempts: state.settings.smtp_max_retries,
            next_attempt_at: utcnow(),
        },
    )
    .await?;
    api_keys::touch_client(state, &api_client).await?;
    Ok(SendMailResponse {
        ok: true,
        status: "queued".into(),
        sender_key: sender.key,
        client_name: api_client.name,
        template_key,
        message_id: None,
        event_id: Some(event.id),
    })
}

async fn resolve_send_request(
    state: &AppState,
    body: SendMailRequest,
) -> Result<(SendMailRequest, Option<String>), ApiError> {
    let Some(template_key) = body.template.clone().filter(|s| !s.is_empty()) else {
        return Ok((body, None));
    };
    let (template, subject, text, html) = templates::render_fields(
        state,
        &template_key,
        &body.variables,
        body.subject.clone(),
        body.text.clone(),
        body.html.clone(),
    )
    .await?;
    let mut resolved = body;
    resolved.subject = Some(subject);
    resolved.text = text;
    resolved.html = html;
    resolved.template = None;
    Ok((resolved, Some(template.key)))
}

pub fn compat_to_send(body: &Value) -> SendMailRequest {
    let mut attachments = Vec::new();
    if let Some(Value::Array(items)) = body.get("attachments") {
        for item in items {
            if !item.is_object() {
                continue;
            }
            attachments.push(MailAttachment {
                filename: item
                    .get("filename")
                    .and_then(|v| v.as_str())
                    .unwrap_or("attachment.bin")
                    .to_string(),
                content_base64: item
                    .get("contentBase64")
                    .or_else(|| item.get("content_base64"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                mime_type: item
                    .get("mimeType")
                    .or_else(|| item.get("mime_type"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("application/octet-stream")
                    .to_string(),
            });
        }
    }
    SendMailRequest {
        sender: body
            .get("sender")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        template: None,
        variables: Default::default(),
        to: split_addrs(body.get("to").unwrap_or(&Value::Null)),
        cc: split_addrs(body.get("cc").unwrap_or(&Value::Null)),
        bcc: vec![],
        subject: Some(
            body.get("subject")
                .and_then(|v| v.as_str())
                .unwrap_or("Sin asunto")
                .to_string(),
        ),
        text: body
            .get("bodyText")
            .or_else(|| body.get("text"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        html: body
            .get("bodyHtml")
            .or_else(|| body.get("html"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        reply_to: body
            .get("replyTo")
            .or_else(|| body.get("reply_to"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        attachments,
    }
}

fn split_addrs(raw: &Value) -> Vec<String> {
    match raw {
        Value::Array(items) => items
            .iter()
            .map(|x| x.as_str().unwrap_or("").trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        Value::String(s) => s
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => vec![],
    }
}
