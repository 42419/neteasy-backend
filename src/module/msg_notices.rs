//! 移植自 NeteaseCloudMusicApi 的 `module/msg_notices.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(30)),
        "time": query.or("lasttime", json!(-1)),
    }));
    request.request("/api/msg/notices", data, create_option(&query, "weapi")).await
}
