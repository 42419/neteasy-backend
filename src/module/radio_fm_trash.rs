//! 移植自 NeteaseCloudMusicApi 的 `module/radio_fm_trash.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "songId": query.val("id"),
        "alg": "RT",
        "time": query.or("time", json!(25)),
    }));
    request
        .request("/api/radio/trash/add", data, create_option(&query, "weapi"))
        .await
}
