use chrono::{NaiveDateTime, Utc};

mod clients;
mod events;
mod senders;
mod templates;

pub use clients::*;
pub use events::*;
pub use senders::*;
pub use templates::*;

#[macro_export]
macro_rules! on_db {
    ($db:expr, |$p:ident| $body:expr) => {
        match $db {
            $crate::db::Db::Mysql($p) => $body,
            $crate::db::Db::Sqlite($p) => $body,
        }
    };
}

pub fn utcnow() -> NaiveDateTime {
    Utc::now().naive_utc()
}
