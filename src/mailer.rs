use base64::Engine;
use lettre::message::{header::ContentType, Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::crypto::decrypt_secret;
use crate::models::Sender;
use crate::schemas::SendMailRequest;
use crate::AppState;

const TRANSIENT: &[u16] = &[421, 450, 451, 452, 454];

#[derive(Debug)]
pub struct MailDeliveryError {
    pub message: String,
    pub retryable: bool,
}

pub async fn send_once(
    state: &AppState,
    sender: &Sender,
    payload: &SendMailRequest,
) -> Result<String, MailDeliveryError> {
    let password = decrypt_secret(&state.settings, &sender.password_encrypted).map_err(|e| {
        MailDeliveryError {
            message: e,
            retryable: false,
        }
    })?;
    let (email, message_id) = build_message(sender, payload)?;
    let creds = Credentials::new(sender.username.clone(), password);
    let builder = if sender.use_ssl {
        AsyncSmtpTransport::<Tokio1Executor>::relay(&sender.smtp_host)
    } else if sender.use_tls {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&sender.smtp_host)
    } else {
        Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(
            &sender.smtp_host,
        ))
    }
    .map_err(|e| MailDeliveryError {
        message: e.to_string(),
        retryable: true,
    })?;
    let mailer = builder
        .port(sender.smtp_port as u16)
        .credentials(creds)
        .timeout(Some(std::time::Duration::from_secs(30)))
        .build();

    match mailer.send(email).await {
        Ok(_) => Ok(message_id),
        Err(err) => {
            let retryable = err
                .status()
                .map(|c| TRANSIENT.contains(&u16::from(c)))
                .unwrap_or(true);
            Err(MailDeliveryError {
                message: err.to_string(),
                retryable,
            })
        }
    }
}

fn build_message(
    sender: &Sender,
    payload: &SendMailRequest,
) -> Result<(Message, String), MailDeliveryError> {
    let from_name = if sender.from_name.is_empty() {
        sender.from_email.clone()
    } else {
        sender.from_name.clone()
    };
    let from: Mailbox = format!("{from_name} <{}>", sender.from_email)
        .parse()
        .map_err(|e: lettre::address::AddressError| MailDeliveryError {
            message: e.to_string(),
            retryable: false,
        })?;
    let mut builder = Message::builder().from(from);
    for addr in &payload.to {
        builder = builder.to(parse_mbox(addr)?);
    }
    for addr in &payload.cc {
        builder = builder.cc(parse_mbox(addr)?);
    }
    for addr in &payload.bcc {
        builder = builder.bcc(parse_mbox(addr)?);
    }
    if let Some(reply) = &payload.reply_to {
        builder = builder.reply_to(parse_mbox(reply)?);
    }
    let subject = payload.subject.clone().unwrap_or_default();
    builder = builder.subject(subject);

    let domain = sender.from_email.split('@').nth(1).unwrap_or("localhost");
    let message_id = format!("<{}@{}>", uuid::Uuid::new_v4(), domain);
    builder = builder.message_id(Some(message_id.clone()));

    let mut mixed = MultiPart::mixed().build();
    let text = payload.text.clone().unwrap_or_default();
    let html = payload.html.clone();
    mixed = if let Some(html) = html.filter(|h| !h.is_empty()) {
        if !text.is_empty() {
            mixed.multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::plain(text))
                    .singlepart(SinglePart::html(html)),
            )
        } else {
            mixed.singlepart(SinglePart::html(html))
        }
    } else {
        mixed.singlepart(SinglePart::plain(text))
    };

    for att in &payload.attachments {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(att.content_base64.as_bytes())
            .map_err(|e| MailDeliveryError {
                message: e.to_string(),
                retryable: false,
            })?;
        let mime = att.mime_type.parse::<ContentType>().unwrap_or_else(|_| {
            ContentType::parse("application/octet-stream").expect("octet-stream")
        });
        mixed = mixed.singlepart(Attachment::new(att.filename.clone()).body(raw, mime));
    }

    let email = builder.multipart(mixed).map_err(|e| MailDeliveryError {
        message: e.to_string(),
        retryable: false,
    })?;
    Ok((email, message_id))
}

fn parse_mbox(addr: &str) -> Result<Mailbox, MailDeliveryError> {
    addr.parse()
        .map_err(|e: lettre::address::AddressError| MailDeliveryError {
            message: e.to_string(),
            retryable: false,
        })
}
