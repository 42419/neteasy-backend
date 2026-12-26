//! 移植自 NeteaseCloudMusicApi 的 `module/record_recent_playlist.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "limit": query.or("limit", json!(100)) }));
    request.request("/api/play-record/playlist/list", data, create_option(&query, "weapi")).await
}
