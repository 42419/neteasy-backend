//! 移植自 NeteaseCloudMusicApi 的 `module/msg_private.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "offset": query.or("offset", json!(0)),
        "limit": query.or("limit", json!(30)),
        "total": "true",
    }));
    request.request("/api/msg/private/users", data, create_option(&query, "weapi")).await
}
