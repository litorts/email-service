use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

fn placeholder() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{\{\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*\}\}").unwrap())
}

pub fn render_template(
    content: &str,
    variables: &HashMap<String, Value>,
) -> Result<String, String> {
    if content.is_empty() {
        return Ok(String::new());
    }
    let mut missing = None;
    let out = placeholder().replace_all(content, |caps: &regex::Captures| {
        let key = caps.get(1).unwrap().as_str();
        match variables.get(key) {
            Some(v) => value_to_py_str(v),
            None => {
                missing = Some(format!("variable de template no definida: {key}"));
                String::new()
            }
        }
    });
    if let Some(err) = missing {
        Err(err)
    } else {
        Ok(out.into_owned())
    }
}

fn value_to_py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn replaces_placeholders() {
        let mut vars = HashMap::new();
        vars.insert("nombre".into(), json!("Carlos"));
        let out = render_template("Hola {{ nombre }}", &vars).unwrap();
        assert_eq!(out, "Hola Carlos");
    }

    #[test]
    fn missing_var_errors() {
        let vars = HashMap::new();
        let err = render_template("{{x}}", &vars).unwrap_err();
        assert!(err.contains("x"));
    }
}
