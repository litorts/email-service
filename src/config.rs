use std::env;
use std::net::IpAddr;
use std::str::FromStr;

#[derive(Clone, Debug)]
pub struct Settings {
    pub app_name: String,
    pub debug: bool,
    pub internal_api_token: String,
    pub email_encryption_key: String,
    pub database_url_override: String,
    pub mysql_host: String,
    pub mysql_port: u16,
    pub mysql_database: String,
    pub mysql_user: String,
    pub mysql_password: String,
    pub trusted_cidrs: String,
    pub smtp_max_retries: i32,
    pub smtp_retry_base_seconds: f64,
    pub queue_poll_seconds: f64,
    pub queue_batch_size: i64,
}

impl Settings {
    pub fn from_env() -> Result<Self, String> {
        let _ = dotenvy::dotenv();
        let internal_api_token = required("INTERNAL_API_TOKEN")?;
        let email_encryption_key = required("EMAIL_ENCRYPTION_KEY")?;
        let smtp_max_retries = parse_or("SMTP_MAX_RETRIES", 5i32)?;
        if !(1..=5).contains(&smtp_max_retries) {
            return Err("SMTP_MAX_RETRIES debe estar entre 1 y 5".into());
        }
        let smtp_retry_base_seconds = parse_or("SMTP_RETRY_BASE_SECONDS", 1.0f64)?;
        if !(0.5..=10.0).contains(&smtp_retry_base_seconds) {
            return Err("SMTP_RETRY_BASE_SECONDS debe estar entre 0.5 y 10".into());
        }
        let queue_poll_seconds = parse_or("QUEUE_POLL_SECONDS", 20.0f64)?;
        if !(5.0..=120.0).contains(&queue_poll_seconds) {
            return Err("QUEUE_POLL_SECONDS debe estar entre 5 y 120".into());
        }
        let queue_batch_size = parse_or("QUEUE_BATCH_SIZE", 5i64)?;
        if !(1..=50).contains(&queue_batch_size) {
            return Err("QUEUE_BATCH_SIZE debe estar entre 1 y 50".into());
        }
        Ok(Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "castbar-email-service".into()),
            debug: env_bool("DEBUG", false),
            internal_api_token,
            email_encryption_key,
            database_url_override: env::var("DATABASE_URL").unwrap_or_default(),
            mysql_host: env::var("MYSQL_HOST").unwrap_or_else(|_| "mysql".into()),
            mysql_port: parse_or("MYSQL_PORT", 3306u16)?,
            mysql_database: env::var("MYSQL_DATABASE").unwrap_or_else(|_| "email_service".into()),
            mysql_user: env::var("MYSQL_USER").unwrap_or_else(|_| "email_service".into()),
            mysql_password: env::var("MYSQL_PASSWORD").unwrap_or_default(),
            trusted_cidrs: env::var("TRUSTED_CIDRS")
                .unwrap_or_else(|_| "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8".into()),
            smtp_max_retries,
            smtp_retry_base_seconds,
            queue_poll_seconds,
            queue_batch_size,
        })
    }

    pub fn database_url(&self) -> String {
        let raw = self.database_url_override.trim();
        if !raw.is_empty() {
            return normalize_db_url(raw);
        }
        let user = urlencoding::encode(&self.mysql_user);
        let pass = urlencoding::encode(&self.mysql_password);
        format!(
            "mysql://{user}:{pass}@{}:{}/{}?charset=utf8mb4&ssl-mode=DISABLED",
            self.mysql_host, self.mysql_port, self.mysql_database
        )
    }

    pub fn trusted_networks(&self) -> Vec<String> {
        self.trusted_cidrs
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}

pub fn normalize_db_url(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("sqlite:////") {
        let base = format!("sqlite:///{rest}");
        return if base.contains('?') {
            base
        } else {
            format!("{base}?mode=rwc")
        };
    }
    if let Some(rest) = url.strip_prefix("mysql+pymysql://") {
        return with_mysql_ssl_disabled(&format!("mysql://{rest}"));
    }
    if url.starts_with("mysql://") {
        return with_mysql_ssl_disabled(url);
    }
    url.to_string()
}

fn with_mysql_ssl_disabled(url: &str) -> String {
    if url.contains("ssl-mode=") {
        url.to_string()
    } else if url.contains('?') {
        format!("{url}&ssl-mode=DISABLED")
    } else {
        format!("{url}?ssl-mode=DISABLED")
    }
}

pub fn ip_in_cidrs(ip: IpAddr, cidrs: &[String]) -> bool {
    cidrs.iter().any(|c| cidr_contains(c, ip))
}

fn cidr_contains(cidr: &str, ip: IpAddr) -> bool {
    let (net, prefix) = match cidr.split_once('/') {
        Some((n, p)) => (n, p.parse::<u8>().ok()),
        None => (cidr, None),
    };
    let Ok(net_ip) = IpAddr::from_str(net) else {
        return false;
    };
    match (net_ip, ip, prefix) {
        (IpAddr::V4(net), IpAddr::V4(ip), prefix) => {
            let prefix = prefix.unwrap_or(32);
            if prefix > 32 {
                return false;
            }
            let mask = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            (u32::from(net) & mask) == (u32::from(ip) & mask)
        }
        (IpAddr::V6(net), IpAddr::V6(ip), prefix) => {
            let prefix = prefix.unwrap_or(128);
            if prefix > 128 {
                return false;
            }
            let mask = if prefix == 0 {
                0
            } else {
                u128::MAX << (128 - prefix)
            };
            (u128::from(net) & mask) == (u128::from(ip) & mask)
        }
        _ => false,
    }
}

fn required(key: &str) -> Result<String, String> {
    let value = env::var(key).unwrap_or_default();
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        Err(format!("{key} no puede estar vacío"))
    } else {
        Ok(trimmed)
    }
}

fn parse_or<T: FromStr>(key: &str, default: T) -> Result<T, String> {
    match env::var(key) {
        Ok(v) if !v.trim().is_empty() => v.trim().parse().map_err(|_| format!("{key} inválido")),
        _ => Ok(default),
    }
}

fn env_bool(key: &str, default: bool) -> bool {
    match env::var(key) {
        Ok(v) => matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"),
        Err(_) => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};

    #[test]
    fn cidr_private_ranges() {
        let cidrs = vec!["10.0.0.0/8".into(), "127.0.0.0/8".into()];
        assert!(ip_in_cidrs(IpAddr::V4(Ipv4Addr::new(10, 1, 2, 3)), &cidrs));
        assert!(ip_in_cidrs(IpAddr::V4(Ipv4Addr::LOCALHOST), &cidrs));
        assert!(!ip_in_cidrs(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)), &cidrs));
        assert!(!ip_in_cidrs(IpAddr::V6(Ipv6Addr::LOCALHOST), &cidrs));
    }

    #[test]
    fn sqlite_python_url() {
        assert_eq!(
            normalize_db_url("sqlite:////tmp/email.db"),
            "sqlite:///tmp/email.db?mode=rwc"
        );
        assert_eq!(
            normalize_db_url("mysql+pymysql://u:p@mysql:3306/email_service"),
            "mysql://u:p@mysql:3306/email_service?ssl-mode=DISABLED"
        );
    }
}
