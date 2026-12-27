//! 移植自 NeteaseCloudMusicApi 的 `module/song_lyrics_mark.js`。
//! 歌词摘录信息。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/song/play/lyrics/mark/song", data, create_option(&query, "")).await
}
