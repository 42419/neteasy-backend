//! 移植自 NeteaseCloudMusicApi 的 `module/song_like_check.js`。
//! 歌曲是否喜爱。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "trackIds": query.val("ids") }));
    request.request("/api/song/like/check", data, create_option(&query, "")).await
}
