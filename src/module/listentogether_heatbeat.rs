//! 移植自 NeteaseCloudMusicApi 的 `module/listentogether_heatbeat.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "roomId": query.val("roomId"),
        "songId": query.val("songId"),
        "playStatus": query.val("playStatus"),
        "progress": query.val("progress"),
    }));
    request.request("/api/listen/together/heartbeat", data, create_option(&query, "")).await
}
