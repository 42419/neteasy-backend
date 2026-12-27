//! 移植自 NeteaseCloudMusicApi 的 `module/api.js`。
use crate::util::index::{cookie_to_json, js_value_truthy, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{json, Map, Value};

pub async fn handle(mut query: Query, request: &Request) -> AnswerResult {
    // 上游把 undefined 直接传给 request，在拼接加密 URL 时抛 TypeError，对外表现为 404 Not Found。
    let Some(uri) = query.get("uri").map(str::to_string) else {
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    // 上游：typeof query.data === 'string' ? JSON.parse(query.data) : query.data || {}
    let mut data = match query.value("data") {
        Some(Value::String(raw)) => serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({})),
        Some(v) if js_value_truthy(&v) => v,
        _ => json!({}),
    };
    if let Value::Object(map) = &mut data {
        if let Some(cookie) = map.get("cookie").and_then(Value::as_str) {
            let parsed = cookie_to_json(cookie);
            let cookie_obj: Map<String, Value> = parsed
                .clone()
                .into_iter()
                .map(|(k, v)| (k, Value::String(v)))
                .collect();
            map.insert("cookie".into(), Value::Object(cookie_obj));
            query.cookie = parsed;
        }
    }
    let crypto = query.truthy("crypto").unwrap_or("").to_string();
    request
        .request_value(&uri, data, create_option(&query, &crypto))
        .await
}
