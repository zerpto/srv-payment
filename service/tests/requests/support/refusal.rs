use serde_json::Value;

/// The `error.message` of a refusal, empty when the body has none. The API
/// sends no error code, so the message text tells the refusals apart.
pub fn message(resp: &Value) -> String {
    resp["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}
