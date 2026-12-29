use chrono::Datelike;

use crate::db::Db;
use crate::models::ApiClient;
use crate::on_db;
use crate::store::utcnow;

pub async fn list_clients(db: &Db) -> Result<Vec<ApiClient>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, ApiClient>("SELECT * FROM api_clients ORDER BY name")
            .fetch_all(p)
            .await
    })
}

pub async fn get_client_by_name(db: &Db, name: &str) -> Result<Option<ApiClient>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, ApiClient>("SELECT * FROM api_clients WHERE name = ?")
            .bind(name)
            .fetch_optional(p)
            .await
    })
}

pub async fn get_client_by_hash(db: &Db, hash: &str) -> Result<Option<ApiClient>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, ApiClient>("SELECT * FROM api_clients WHERE key_hash = ?")
            .bind(hash)
            .fetch_optional(p)
            .await
    })
}

pub async fn insert_client(
    db: &Db,
    name: &str,
    prefix: &str,
    hash: &str,
    enabled: bool,
    allowed: &str,
    monthly_limit: Option<i32>,
) -> Result<ApiClient, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "INSERT INTO api_clients (name, key_prefix, key_hash, enabled, allowed_sender_keys, monthly_limit)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(name)
        .bind(prefix)
        .bind(hash)
        .bind(enabled)
        .bind(allowed)
        .bind(monthly_limit)
        .execute(p)
        .await
        .map(|_| ())
    })?;
    get_client_by_name(db, name)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

pub async fn save_client(db: &Db, c: &ApiClient) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "UPDATE api_clients SET enabled=?, allowed_sender_keys=?, monthly_limit=?, last_used_at=?
             WHERE id=?",
        )
        .bind(c.enabled)
        .bind(&c.allowed_sender_keys)
        .bind(c.monthly_limit)
        .bind(c.last_used_at)
        .bind(c.id)
        .execute(p)
        .await
        .map(|_| ())
    })
}

pub async fn delete_client(db: &Db, id: i64) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query("DELETE FROM api_clients WHERE id = ?")
            .bind(id)
            .execute(p)
            .await
            .map(|_| ())
    })
}

pub async fn count_monthly_sends(db: &Db, client_id: i64) -> Result<i64, sqlx::Error> {
    let start = utcnow()
        .date()
        .with_day(1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    on_db!(db, |p| {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM email_events
             WHERE api_client_id = ? AND status = 'sent' AND created_at >= ?",
        )
        .bind(client_id)
        .bind(start)
        .fetch_one(p)
        .await
    })
}
