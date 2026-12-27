//! 移植自 NeteaseCloudMusicApi 的 `module/msg_private_history.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "userId": query.val("uid"),
        "limit": query.or("limit", json!(30)),
        "time": query.or("before", json!(0)),
        "total": "true",
    }));
    request.request("/api/msg/private/history", data, create_option(&query, "weapi")).await
}
