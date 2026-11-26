use axum::http::{HeaderName, HeaderValue};
use loco_rs::TestServer;
use serde_json::Value;

/// Calls the API as `token`'s session, with an `Idempotency-Key` when `key`
/// names one. Returns the status and the JSON body (`null` when there is none).
pub async fn call(
    request: &TestServer,
    method: &str,
    path: &str,
    token: &str,
    body: Option<Value>,
    key: Option<&str>,
) -> (u16, Value) {
    let mut req = match method {
        "GET" => request.get(path),
        "POST" => request.post(path),
        "PATCH" => request.patch(path),
        _ => request.delete(path),
    }
    .add_header(
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
    );
    if let Some(key) = key {
        req = req.add_header(
            HeaderName::from_static("idempotency-key"),
            HeaderValue::from_str(key).unwrap(),
        );
    }
    if let Some(body) = body {
        req = req.json(&body);
    }
    let res = req.await;
    let status = res.status_code().as_u16();
    let text = res.text();
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}
