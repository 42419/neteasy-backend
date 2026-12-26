//! 移植自 NeteaseCloudMusicApi 的 `module/song_dynamic_cover.js`。
//! 歌曲动态封面。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/songplay/dynamic-cover", data, create_option(&query, "")).await
}
