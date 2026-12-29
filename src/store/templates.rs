use crate::db::Db;
use crate::models::EmailTemplate;
use crate::on_db;

pub async fn list_templates(db: &Db) -> Result<Vec<EmailTemplate>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, EmailTemplate>("SELECT * FROM email_templates ORDER BY `key`")
            .fetch_all(p)
            .await
    })
}

pub async fn get_template(db: &Db, key: &str) -> Result<Option<EmailTemplate>, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query_as::<_, EmailTemplate>("SELECT * FROM email_templates WHERE `key` = ?")
            .bind(key)
            .fetch_optional(p)
            .await
    })
}

pub async fn insert_template(
    db: &Db,
    key: &str,
    label: &str,
    subject: &str,
    text: &Option<String>,
    html: &Option<String>,
    enabled: bool,
) -> Result<EmailTemplate, sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "INSERT INTO email_templates (`key`, label, subject, text, html, enabled)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(key)
        .bind(label)
        .bind(subject)
        .bind(text)
        .bind(html)
        .bind(enabled)
        .execute(p)
        .await
        .map(|_| ())
    })?;
    get_template(db, key).await?.ok_or(sqlx::Error::RowNotFound)
}

pub async fn save_template(db: &Db, t: &EmailTemplate) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query(
            "UPDATE email_templates SET label=?, subject=?, text=?, html=?, enabled=? WHERE id=?",
        )
        .bind(&t.label)
        .bind(&t.subject)
        .bind(&t.text)
        .bind(&t.html)
        .bind(t.enabled)
        .bind(t.id)
        .execute(p)
        .await
        .map(|_| ())
    })
}

pub async fn delete_template(db: &Db, id: i64) -> Result<(), sqlx::Error> {
    on_db!(db, |p| {
        sqlx::query("DELETE FROM email_templates WHERE id = ?")
            .bind(id)
            .execute(p)
            .await
            .map(|_| ())
    })
}
