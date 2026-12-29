use sqlx::{MySqlPool, SqlitePool};

pub(crate) async fn create_mysql(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    for stmt in MYSQL_DDL {
        sqlx::query(stmt).execute(pool).await?;
    }
    migrate_mysql(pool).await
}

pub(crate) async fn create_sqlite(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(pool)
        .await?;
    for stmt in SQLITE_DDL {
        sqlx::query(stmt).execute(pool).await?;
    }
    Ok(())
}

async fn migrate_mysql(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    let cols: Vec<(String, String)> = sqlx::query_as(
        "SELECT CAST(COLUMN_NAME AS CHAR), CAST(COLUMN_TYPE AS CHAR)
         FROM information_schema.COLUMNS
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'email_events'",
    )
    .fetch_all(pool)
    .await?;
    if cols.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = cols.iter().map(|(n, _)| n.as_str()).collect();
    if !names.contains(&"template_key") {
        sqlx::query("ALTER TABLE email_events ADD COLUMN template_key VARCHAR(64) NULL")
            .execute(pool)
            .await?;
        sqlx::query(
            "ALTER TABLE email_events ADD INDEX ix_email_events_template_key (template_key)",
        )
        .execute(pool)
        .await?;
    }
    if !names.contains(&"payload_json") {
        sqlx::query("ALTER TABLE email_events ADD COLUMN payload_json LONGTEXT NULL")
            .execute(pool)
            .await?;
    } else if let Some((_, ty)) = cols.iter().find(|(n, _)| n == "payload_json") {
        if !ty.to_ascii_lowercase().contains("longtext") {
            sqlx::query("ALTER TABLE email_events MODIFY COLUMN payload_json LONGTEXT NULL")
                .execute(pool)
                .await?;
        }
    }
    if !names.contains(&"attempts") {
        sqlx::query("ALTER TABLE email_events ADD COLUMN attempts INT NOT NULL DEFAULT 0")
            .execute(pool)
            .await?;
    }
    if !names.contains(&"max_attempts") {
        sqlx::query("ALTER TABLE email_events ADD COLUMN max_attempts INT NOT NULL DEFAULT 5")
            .execute(pool)
            .await?;
    }
    if !names.contains(&"next_attempt_at") {
        sqlx::query("ALTER TABLE email_events ADD COLUMN next_attempt_at DATETIME NULL")
            .execute(pool)
            .await?;
        sqlx::query(
            "ALTER TABLE email_events ADD INDEX ix_email_events_next_attempt_at (next_attempt_at)",
        )
        .execute(pool)
        .await?;
    }
    Ok(())
}

const MYSQL_DDL: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS senders (
        id INT AUTO_INCREMENT PRIMARY KEY,
        `key` VARCHAR(64) NOT NULL,
        label VARCHAR(120) NOT NULL DEFAULT '',
        smtp_host VARCHAR(255) NOT NULL,
        smtp_port INT NOT NULL DEFAULT 587,
        use_tls TINYINT(1) NOT NULL DEFAULT 1,
        use_ssl TINYINT(1) NOT NULL DEFAULT 0,
        username VARCHAR(255) NOT NULL,
        password_encrypted TEXT NOT NULL,
        from_email VARCHAR(255) NOT NULL,
        from_name VARCHAR(120) NOT NULL DEFAULT '',
        is_default TINYINT(1) NOT NULL DEFAULT 0,
        enabled TINYINT(1) NOT NULL DEFAULT 1,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
        UNIQUE KEY uq_senders_key (`key`),
        KEY ix_senders_key (`key`),
        KEY ix_senders_is_default (is_default),
        KEY ix_senders_enabled (enabled)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4",
    "CREATE TABLE IF NOT EXISTS api_clients (
        id INT AUTO_INCREMENT PRIMARY KEY,
        name VARCHAR(64) NOT NULL,
        key_prefix VARCHAR(16) NOT NULL,
        key_hash VARCHAR(64) NOT NULL,
        enabled TINYINT(1) NOT NULL DEFAULT 1,
        allowed_sender_keys TEXT NOT NULL,
        monthly_limit INT NULL,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
        last_used_at DATETIME NULL,
        UNIQUE KEY uq_api_clients_name (name),
        UNIQUE KEY uq_api_clients_key_hash (key_hash),
        KEY ix_api_clients_name (name),
        KEY ix_api_clients_key_prefix (key_prefix),
        KEY ix_api_clients_enabled (enabled)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4",
    "CREATE TABLE IF NOT EXISTS email_templates (
        id INT AUTO_INCREMENT PRIMARY KEY,
        `key` VARCHAR(64) NOT NULL,
        label VARCHAR(120) NOT NULL DEFAULT '',
        subject VARCHAR(998) NOT NULL,
        text TEXT NULL,
        html TEXT NULL,
        enabled TINYINT(1) NOT NULL DEFAULT 1,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        updated_at DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
        UNIQUE KEY uq_email_templates_key (`key`),
        KEY ix_email_templates_key (`key`),
        KEY ix_email_templates_enabled (enabled)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4",
    "CREATE TABLE IF NOT EXISTS email_events (
        id INT AUTO_INCREMENT PRIMARY KEY,
        api_client_id INT NOT NULL,
        sender_id INT NULL,
        sender_key VARCHAR(64) NOT NULL DEFAULT '',
        template_key VARCHAR(64) NULL,
        to_count INT NOT NULL DEFAULT 0,
        cc_count INT NOT NULL DEFAULT 0,
        bcc_count INT NOT NULL DEFAULT 0,
        recipient_total INT NOT NULL DEFAULT 0,
        status VARCHAR(16) NOT NULL,
        payload_json LONGTEXT NULL,
        attempts INT NOT NULL DEFAULT 0,
        max_attempts INT NOT NULL DEFAULT 5,
        next_attempt_at DATETIME NULL,
        message_id VARCHAR(255) NULL,
        error_code VARCHAR(32) NULL,
        error_message TEXT NULL,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        sent_at DATETIME NULL,
        KEY ix_email_events_api_client_id (api_client_id),
        KEY ix_email_events_template_key (template_key),
        KEY ix_email_events_status (status),
        KEY ix_email_events_next_attempt_at (next_attempt_at),
        KEY ix_email_events_created_at (created_at),
        CONSTRAINT fk_email_events_client FOREIGN KEY (api_client_id) REFERENCES api_clients(id)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4",
];

const SQLITE_DDL: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS senders (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        key TEXT NOT NULL UNIQUE,
        label TEXT NOT NULL DEFAULT '',
        smtp_host TEXT NOT NULL,
        smtp_port INTEGER NOT NULL DEFAULT 587,
        use_tls INTEGER NOT NULL DEFAULT 1,
        use_ssl INTEGER NOT NULL DEFAULT 0,
        username TEXT NOT NULL,
        password_encrypted TEXT NOT NULL,
        from_email TEXT NOT NULL,
        from_name TEXT NOT NULL DEFAULT '',
        is_default INTEGER NOT NULL DEFAULT 0,
        enabled INTEGER NOT NULL DEFAULT 1,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
    )",
    "CREATE TABLE IF NOT EXISTS api_clients (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL UNIQUE,
        key_prefix TEXT NOT NULL,
        key_hash TEXT NOT NULL UNIQUE,
        enabled INTEGER NOT NULL DEFAULT 1,
        allowed_sender_keys TEXT NOT NULL DEFAULT '',
        monthly_limit INTEGER NULL,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        last_used_at DATETIME NULL
    )",
    "CREATE TABLE IF NOT EXISTS email_templates (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        key TEXT NOT NULL UNIQUE,
        label TEXT NOT NULL DEFAULT '',
        subject TEXT NOT NULL,
        text TEXT NULL,
        html TEXT NULL,
        enabled INTEGER NOT NULL DEFAULT 1,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
    )",
    "CREATE TABLE IF NOT EXISTS email_events (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        api_client_id INTEGER NOT NULL,
        sender_id INTEGER NULL,
        sender_key TEXT NOT NULL DEFAULT '',
        template_key TEXT NULL,
        to_count INTEGER NOT NULL DEFAULT 0,
        cc_count INTEGER NOT NULL DEFAULT 0,
        bcc_count INTEGER NOT NULL DEFAULT 0,
        recipient_total INTEGER NOT NULL DEFAULT 0,
        status TEXT NOT NULL,
        payload_json TEXT NULL,
        attempts INTEGER NOT NULL DEFAULT 0,
        max_attempts INTEGER NOT NULL DEFAULT 5,
        next_attempt_at DATETIME NULL,
        message_id TEXT NULL,
        error_code TEXT NULL,
        error_message TEXT NULL,
        created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
        sent_at DATETIME NULL
    )",
];
