//! 移植自 NeteaseCloudMusicApi 的 `module/song_red_count.js`。
//! 歌曲的红心数（被多少人喜欢）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/song/red/count", data, create_option(&query, "")).await
}
