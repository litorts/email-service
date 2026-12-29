use serde_json::Value;

pub fn looks_like_email(value: &str) -> bool {
    let value = value.trim();
    let Some((user, host)) = value.split_once('@') else {
        return false;
    };
    !user.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
}

pub fn key_ok(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    value.len() <= 64
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

pub fn parse_allowed_keys(raw: &str) -> Vec<String> {
    if raw.trim().is_empty() {
        return vec![];
    }
    if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(raw) {
        return items
            .iter()
            .filter_map(|v| v.as_str())
            .map(|s| s.to_lowercase().trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    raw.split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn serialize_allowed_keys(keys: &[String]) -> String {
    if keys.is_empty() {
        return String::new();
    }
    let lowered: Vec<String> = keys
        .iter()
        .map(|k| k.to_lowercase().trim().to_string())
        .collect();
    serde_json::to_string(&lowered).unwrap_or_default()
}

pub fn infer_tls_flags(port: i32, use_tls: Option<bool>, use_ssl: Option<bool>) -> (bool, bool) {
    if use_tls.is_some() || use_ssl.is_some() {
        return (use_tls.unwrap_or(false), use_ssl.unwrap_or(false));
    }
    match port {
        465 => (false, true),
        587 => (true, false),
        25 => (false, false),
        _ => (true, false),
    }
}

pub(crate) fn body_too_long(text: &Option<String>, html: &Option<String>) -> Option<&'static str> {
    if text.as_ref().is_some_and(|s| s.len() > 500_000) {
        return Some("text demasiado largo");
    }
    if html.as_ref().is_some_and(|s| s.len() > 2_000_000) {
        return Some("html demasiado largo");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tls_inference() {
        assert_eq!(infer_tls_flags(465, None, None), (false, true));
        assert_eq!(infer_tls_flags(587, None, None), (true, false));
        assert_eq!(infer_tls_flags(25, None, None), (false, false));
        assert_eq!(
            infer_tls_flags(2525, Some(false), Some(false)),
            (false, false)
        );
    }
}
