//! 移植自 NeteaseCloudMusicApi 的 `module/song_creators.js`。
//! 歌曲的创作者（作曲、作词等）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/song/creators", data, create_option(&query, "")).await
}
