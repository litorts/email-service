use crate::db::Db;
use crate::models::Sender;
use crate::on_db;

pub struct SenderInsert {
    pub key: String,
    pub label: String,
    pub smtp_host: String,
    pub smtp_port: i32,
    pub use_tls: bool,
    pub use_ssl: bool,
    pub username: String,
    pub password_encrypted: String,
    pub from_email: String,
    pub from_name: String,
    pub is_default: bool,
    pub enabled: bool,
}

pub async fn list_senders(db: &Db) -> Result<Vec<Sender>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, Sender>("SELECT * FROM senders ORDER BY `key`")
            .fetch_all(p)
            .await
    })
}

pub async fn get_sender(db: &Db, key: &str) -> Result<Option<Sender>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, Sender>("SELECT * FROM senders WHERE `key` = ?")
            .bind(key)
            .fetch_optional(p)
            .await
    })
}

pub async fn default_sender(db: &Db) -> Result<Option<Sender>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, Sender>(
            "SELECT * FROM senders WHERE is_default = 1 AND enabled = 1 LIMIT 1",
        )
        .fetch_optional(p)
        .await
    })
}

pub async fn first_enabled_sender(db: &Db) -> Result<Option<Sender>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, Sender>("SELECT * FROM senders WHERE enabled = 1 ORDER BY id LIMIT 1")
            .fetch_optional(p)
            .await
    })
}

pub async fn clear_default(db: &Db, except_id: Option<i64>) -> Result<(), sqlx::Error> {
    match except_id {
        Some(id) => on_db!(db, |p| {
            sqlx::query("UPDATE senders SET is_default = 0 WHERE is_default = 1 AND id != ?")
                .bind(id)
                .execute(p)
                .await
                .map(|_| ())
        }),
        None => on_db!(db, |p| {
            sqlx::query("UPDATE senders SET is_default = 0 WHERE is_default = 1")
                .execute(p)
                .await
                .map(|_| ())
        }),
    }
}

pub async fn insert_sender(db: &Db, s: &SenderInsert) -> Result<Sender, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "INSERT INTO senders (`key`, label, smtp_host, smtp_port, use_tls, use_ssl, username,
             password_encrypted, from_email, from_name, is_default, enabled)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&s.key)
        .bind(&s.label)
        .bind(&s.smtp_host)
        .bind(s.smtp_port)
        .bind(s.use_tls)
        .bind(s.use_ssl)
        .bind(&s.username)
        .bind(&s.password_encrypted)
        .bind(&s.from_email)
        .bind(&s.from_name)
        .bind(s.is_default)
        .bind(s.enabled)
        .execute(p)
        .await
        .map(|_| ())
    })?;
    get_sender(db, &s.key)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

pub async fn save_sender(db: &Db, s: &Sender) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "UPDATE senders SET label=?, smtp_host=?, smtp_port=?, use_tls=?, use_ssl=?,
             username=?, password_encrypted=?, from_email=?, from_name=?, is_default=?, enabled=?
             WHERE id=?",
        )
        .bind(&s.label)
        .bind(&s.smtp_host)
        .bind(s.smtp_port)
        .bind(s.use_tls)
        .bind(s.use_ssl)
        .bind(&s.username)
        .bind(&s.password_encrypted)
        .bind(&s.from_email)
        .bind(&s.from_name)
        .bind(s.is_default)
        .bind(s.enabled)
        .bind(s.id)
        .execute(p)
        .await
        .map(|_| ())
    })
}

pub async fn delete_sender(db: &Db, id: i64) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query("DELETE FROM senders WHERE id = ?")
            .bind(id)
            .execute(p)
            .await
            .map(|_| ())
    })
}
