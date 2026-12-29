use fernet::Fernet;
use sha2::{Digest, Sha256};

use crate::config::Settings;

pub fn encrypt_secret(settings: &Settings, plain: &str) -> Result<String, String> {
    let f = Fernet::new(&settings.email_encryption_key)
        .ok_or_else(|| "EMAIL_ENCRYPTION_KEY inválida".to_string())?;
    Ok(f.encrypt(plain.as_bytes()))
}

pub fn decrypt_secret(settings: &Settings, cipher: &str) -> Result<String, String> {
    let f = Fernet::new(&settings.email_encryption_key)
        .ok_or_else(|| "EMAIL_ENCRYPTION_KEY inválida".to_string())?;
    let bytes = f
        .decrypt(cipher)
        .map_err(|_| "no se pudo descifrar el secreto del sender".to_string())?;
    String::from_utf8(bytes).map_err(|_| "no se pudo descifrar el secreto del sender".to_string())
}

/// Same digest as Python: sha256(f"{pepper}:{raw_key}").hexdigest()
pub fn hash_api_key(pepper: &str, raw_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{pepper}:{raw_key}").as_bytes());
    hex::encode(hasher.finalize())
}

pub fn generate_api_key(pepper: &str) -> (String, String, String) {
    use base64::Engine;
    use rand::RngCore;
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    let suffix = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let raw = format!("cbmail_live_{suffix}");
    let prefix = raw.chars().take(12).collect::<String>();
    let hash = hash_api_key(pepper, &raw);
    (raw, prefix, hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_key_hash_matches_python_recipe() {
        let pepper = "test-pepper";
        let raw = "cbmail_live_abc";
        let got = hash_api_key(pepper, raw);
        let mut hasher = Sha256::new();
        hasher.update(b"test-pepper:cbmail_live_abc");
        assert_eq!(got, hex::encode(hasher.finalize()));
        assert_eq!(got.len(), 64);
    }

    #[test]
    fn fernet_roundtrip() {
        let key = Fernet::generate_key();
        let settings = crate::config::Settings {
            app_name: "t".into(),
            debug: false,
            internal_api_token: "t".into(),
            email_encryption_key: key,
            database_url_override: String::new(),
            mysql_host: "mysql".into(),
            mysql_port: 3306,
            mysql_database: "email_service".into(),
            mysql_user: "u".into(),
            mysql_password: "p".into(),
            trusted_cidrs: "127.0.0.0/8".into(),
            smtp_max_retries: 5,
            smtp_retry_base_seconds: 1.0,
            queue_poll_seconds: 20.0,
            queue_batch_size: 5,
        };
        let cipher = encrypt_secret(&settings, "smtp-secret").unwrap();
        assert_eq!(decrypt_secret(&settings, &cipher).unwrap(), "smtp-secret");
    }

    #[test]
    fn generated_key_shape() {
        let (raw, prefix, hash) = generate_api_key("pepper");
        assert!(raw.starts_with("cbmail_live_"));
        assert_eq!(prefix, raw.chars().take(12).collect::<String>());
        assert_eq!(hash, hash_api_key("pepper", &raw));
    }
}
