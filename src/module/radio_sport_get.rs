//! 移植自 NeteaseCloudMusicApi 的 `module/radio_sport_get.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "bpm": query.or("bpm", json!(50)) }));
    request
        .request("/api/radio/sport/get", data, create_option(&query, ""))
        .await
}
