use chrono::Duration;
use tokio::sync::watch;

use crate::mailer::{self, MailDeliveryError};
use crate::models::EmailEvent;
use crate::schemas::SendMailRequest;
use crate::services::senders;
use crate::store::{self, utcnow};
use crate::AppState;

pub async fn run(state: AppState, mut stop: watch::Receiver<bool>) {
    tracing::info!(
        "email queue worker started (poll={:.0}s, max_attempts={})",
        state.settings.queue_poll_seconds,
        state.settings.smtp_max_retries
    );
    loop {
        if *stop.borrow() {
            break;
        }
        if let Err(err) = process_batch(&state).await {
            tracing::error!("email queue worker loop error: {err}");
        }
        let wait = std::time::Duration::from_secs_f64(state.settings.queue_poll_seconds);
        tokio::select! {
            _ = tokio::time::sleep(wait) => {}
            _ = stop.changed() => {
                if *stop.borrow() { break; }
            }
        }
    }
}

pub async fn process_batch(state: &AppState) -> Result<(), sqlx::Error> {
    let due = store::claim_due_events(&state.db, state.settings.queue_batch_size).await?;
    for event in due {
        process_one(state, event).await;
    }
    Ok(())
}

async fn process_one(state: &AppState, event: EmailEvent) {
    match deliver(state, &event).await {
        Ok(message_id) => {
            if let Err(err) = mark_sent(state, event, &message_id).await {
                tracing::error!("mark_sent failed: {err}");
            }
        }
        Err(MailDeliveryError { message, retryable }) => {
            tracing::warn!("email event {} attempt failed: {message}", event.id);
            if let Err(err) = mark_attempt_failed(state, event, &message, retryable).await {
                tracing::error!("mark_attempt_failed: {err}");
            }
        }
    }
}

async fn deliver(state: &AppState, event: &EmailEvent) -> Result<String, MailDeliveryError> {
    let payload_json = event
        .payload_json
        .as_deref()
        .ok_or_else(|| MailDeliveryError {
            message: format!("evento {} sin payload", event.id),
            retryable: false,
        })?;
    let payload: SendMailRequest =
        serde_json::from_str(payload_json).map_err(|e| MailDeliveryError {
            message: e.to_string(),
            retryable: false,
        })?;
    let sender = senders::resolve_sender(
        state,
        Some(event.sender_key.as_str()).filter(|s| !s.is_empty()),
    )
    .await
    .map_err(|e| MailDeliveryError {
        message: e.detail,
        retryable: true,
    })?;
    mailer::send_once(state, &sender, &payload).await
}

async fn mark_sent(
    state: &AppState,
    mut event: EmailEvent,
    message_id: &str,
) -> Result<(), sqlx::Error> {
    event.status = "sent".into();
    event.message_id = Some(message_id.to_string());
    event.sent_at = Some(utcnow());
    event.error_code = None;
    event.error_message = None;
    store::save_event(&state.db, &event).await
}

async fn mark_attempt_failed(
    state: &AppState,
    mut event: EmailEvent,
    error_message: &str,
    retryable: bool,
) -> Result<(), sqlx::Error> {
    event.attempts = event.attempts.saturating_add(1);
    event.error_code = Some("smtp".into());
    event.error_message = Some(error_message.chars().take(2000).collect());
    let max_attempts = if event.max_attempts > 0 {
        event.max_attempts
    } else {
        state.settings.smtp_max_retries
    };
    if !retryable || event.attempts >= max_attempts {
        event.status = "manual".into();
        event.next_attempt_at = None;
    } else {
        let backoff = state.settings.smtp_retry_base_seconds * 2f64.powi(event.attempts - 1);
        event.status = "queued".into();
        event.next_attempt_at = Some(utcnow() + Duration::milliseconds((backoff * 1000.0) as i64));
    }
    store::save_event(&state.db, &event).await
}
