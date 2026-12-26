//! 移植自 NeteaseCloudMusicApi 的 `module/dj_subscriber.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "time": query.or("time", json!("-1")),
        "id": query.val("id"),
        "limit": query.or("limit", json!("20")),
        "total": "true",
    }));
    request
        .request("/api/djradio/subscriber", data, create_option(&query, "weapi"))
        .await
}
