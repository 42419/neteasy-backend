//! 移植自 NeteaseCloudMusicApi 的 `module/song_lyrics_mark_del.js`。
//! 删除摘录歌词。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "markIds": query.val("id") }));
    request.request("/api/song/play/lyrics/mark/del", data, create_option(&query, "")).await
}
