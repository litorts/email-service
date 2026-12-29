mod schema;

use sqlx::mysql::MySqlPoolOptions;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{MySqlPool, SqlitePool};

#[derive(Clone)]
pub enum Db {
    Mysql(MySqlPool),
    Sqlite(SqlitePool),
}

impl Db {
    pub async fn connect(url: &str) -> Result<Self, sqlx::Error> {
        if url.starts_with("sqlite:") {
            let url = if url.contains("mode=") {
                url.to_string()
            } else if url.contains('?') {
                format!("{url}&mode=rwc")
            } else {
                format!("{url}?mode=rwc")
            };
            let pool = SqlitePoolOptions::new()
                .max_connections(5)
                .connect(&url)
                .await?;
            Ok(Db::Sqlite(pool))
        } else {
            let pool = MySqlPoolOptions::new()
                .max_connections(15)
                .connect(url)
                .await?;
            Ok(Db::Mysql(pool))
        }
    }

    pub async fn ping(&self) -> Result<(), sqlx::Error> {
        on_ping(self).await
    }
}

async fn on_ping(db: &Db) -> Result<(), sqlx::Error> {
    match db {
        Db::Mysql(p) => {
            sqlx::query("SELECT 1").execute(p).await?;
        }
        Db::Sqlite(p) => {
            sqlx::query("SELECT 1").execute(p).await?;
        }
    }
    Ok(())
}

pub async fn create_tables(db: &Db) -> Result<(), sqlx::Error> {
    match db {
        Db::Mysql(p) => schema::create_mysql(p).await,
        Db::Sqlite(p) => schema::create_sqlite(p).await,
    }
}
