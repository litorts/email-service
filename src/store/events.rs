use chrono::{Duration, NaiveDateTime};

use crate::db::Db;
use crate::models::EmailEvent;
use crate::on_db;
use crate::store::utcnow;

const CLAIM_LEASE_MINUTES: i64 = 5;

pub struct EventInsert {
    pub api_client_id: i64,
    pub sender_id: Option<i64>,
    pub sender_key: String,
    pub template_key: Option<String>,
    pub to_count: i32,
    pub cc_count: i32,
    pub bcc_count: i32,
    pub recipient_total: i32,
    pub payload_json: String,
    pub max_attempts: i32,
    pub next_attempt_at: NaiveDateTime,
}

pub async fn insert_event(db: &Db, e: &EventInsert) -> Result<EmailEvent, sqlx::Error> {
    let sql = "INSERT INTO email_events (api_client_id, sender_id, sender_key, template_key,
         to_count, cc_count, bcc_count, recipient_total, status, payload_json, attempts,
         max_attempts, next_attempt_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'queued', ?, 0, ?, ?)";
    let id = match db {
        Db::Mysql(p) => sqlx::query(sql)
            .bind(e.api_client_id)
            .bind(e.sender_id)
            .bind(&e.sender_key)
            .bind(&e.template_key)
            .bind(e.to_count)
            .bind(e.cc_count)
            .bind(e.bcc_count)
            .bind(e.recipient_total)
            .bind(&e.payload_json)
            .bind(e.max_attempts)
            .bind(e.next_attempt_at)
            .execute(p)
            .await?
            .last_insert_id() as i64,
        Db::Sqlite(p) => sqlx::query(sql)
            .bind(e.api_client_id)
            .bind(e.sender_id)
            .bind(&e.sender_key)
            .bind(&e.template_key)
            .bind(e.to_count)
            .bind(e.cc_count)
            .bind(e.bcc_count)
            .bind(e.recipient_total)
            .bind(&e.payload_json)
            .bind(e.max_attempts)
            .bind(e.next_attempt_at)
            .execute(p)
            .await?
            .last_insert_rowid(),
    };
    get_event(db, id).await?.ok_or(sqlx::Error::RowNotFound)
}

pub async fn get_event(db: &Db, id: i64) -> Result<Option<EmailEvent>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, EmailEvent>("SELECT * FROM email_events WHERE id = ?")
            .bind(id)
            .fetch_optional(p)
            .await
    })
}

pub async fn list_events(
    db: &Db,
    status: Option<&str>,
    limit: i64,
) -> Result<Vec<EmailEvent>, sqlx::Error> {
    let limit = limit.min(200);
    match status {
        Some(st) => on_db!(db, |p| {
            sqlx::query_as::<_, EmailEvent>(
                "SELECT * FROM email_events WHERE status = ? ORDER BY id DESC LIMIT ?",
            )
            .bind(st)
            .bind(limit)
            .fetch_all(p)
            .await
        }),
        None => on_db!(db, |p| {
            sqlx::query_as::<_, EmailEvent>("SELECT * FROM email_events ORDER BY id DESC LIMIT ?")
                .bind(limit)
                .fetch_all(p)
                .await
        }),
    }
}

pub async fn claim_due_events(db: &Db, limit: i64) -> Result<Vec<EmailEvent>, sqlx::Error> {
    let now = utcnow();
    let lease_until = now + Duration::minutes(CLAIM_LEASE_MINUTES);
    let rows = match db {
        Db::Mysql(p) => {
            let mut tx = p.begin().await?;
            let rows = sqlx::query_as::<_, EmailEvent>(
                "SELECT * FROM email_events
                 WHERE status = 'queued'
                   AND (next_attempt_at IS NULL OR next_attempt_at <= ?)
                   AND payload_json IS NOT NULL
                 ORDER BY id ASC LIMIT ?
                 FOR UPDATE SKIP LOCKED",
            )
            .bind(now)
            .bind(limit)
            .fetch_all(&mut *tx)
            .await?;
            for row in &rows {
                sqlx::query(
                    "UPDATE email_events SET next_attempt_at = ? WHERE id = ? AND status = 'queued'",
                )
                .bind(lease_until)
                .bind(row.id)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
            rows
        }
        Db::Sqlite(p) => {
            let rows = sqlx::query_as::<_, EmailEvent>(
                "SELECT * FROM email_events
                 WHERE status = 'queued'
                   AND (next_attempt_at IS NULL OR next_attempt_at <= ?)
                   AND payload_json IS NOT NULL
                 ORDER BY id ASC LIMIT ?",
            )
            .bind(now)
            .bind(limit)
            .fetch_all(p)
            .await?;
            for row in &rows {
                sqlx::query(
                    "UPDATE email_events SET next_attempt_at = ? WHERE id = ? AND status = 'queued'",
                )
                .bind(lease_until)
                .bind(row.id)
                .execute(p)
                .await?;
            }
            rows
        }
    };
    Ok(rows)
}

pub async fn save_event(db: &Db, e: &EmailEvent) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "UPDATE email_events SET status=?, attempts=?, next_attempt_at=?, message_id=?,
             error_code=?, error_message=?, sent_at=? WHERE id=?",
        )
        .bind(&e.status)
        .bind(e.attempts)
        .bind(e.next_attempt_at)
        .bind(&e.message_id)
        .bind(&e.error_code)
        .bind(&e.error_message)
        .bind(e.sent_at)
        .bind(e.id)
        .execute(p)
        .await
        .map(|_| ())
    })
}

pub async fn usage_summary(db: &Db) -> Result<Vec<(String, String, i64)>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, (String, String, i64)>(
            "SELECT api_clients.name, email_events.status, COUNT(email_events.id)
             FROM email_events
             JOIN api_clients ON email_events.api_client_id = api_clients.id
             GROUP BY api_clients.name, email_events.status
             ORDER BY api_clients.name, email_events.status",
        )
        .fetch_all(p)
        .await
    })
}
