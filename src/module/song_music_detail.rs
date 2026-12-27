//! 移植自 NeteaseCloudMusicApi 的 `module/song_music_detail.js`。
//! 歌曲音质详情。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/song/music/detail/get", data, create_option(&query, "")).await
}
