//! 移植自 NeteaseCloudMusicApi 的 `module/api.js`。
use crate::util::index::{cookie_to_json, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value};

pub async fn handle(mut query: Query, request: &Request) -> AnswerResult {
    // 上游把 undefined 直接传给 request，在拼接加密 URL 时抛 TypeError，对外表现为 404 Not Found。
    let Some(uri) = query.get("uri").map(str::to_string) else {
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let mut data = serde_json::Map::new();
    let mut parsed_from_string = false;
    if let Some(raw) = query.get("data") {
        if let Ok(Value::Object(mut map)) = serde_json::from_str::<Value>(raw) {
            if let Some(cookie) = map.get("cookie").and_then(Value::as_str).map(str::to_string) {
                let parsed = cookie_to_json(&cookie);
                let cookie_obj: Map<String, Value> = parsed
                .clone()
                .into_iter()
                .map(|(k, v)| (k, Value::String(v)))
                .collect();
            map.insert("cookie".into(), Value::Object(cookie_obj));
                query.cookie = parsed;
            }
            data = map;
            parsed_from_string = true;
        }
    }
    if !parsed_from_string {
        if let Some(raw) = query.get("data") {
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) {
                data = map;
            }
        }
    }
    let crypto = query.get("crypto").unwrap_or("").to_string();
    request.request(&uri, data, create_option(&query, &crypto)).await
}
