//! 移植自 NeteaseCloudMusicApi 的 `module/song_lyrics_mark_add.js`。
//! 添加/修改摘录歌词。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "songId": query.val("id"),
        "markId": query.or("markId", json!("")),
        "data": query.or("data", json!("[]")),
    }));
    request.request("/api/song/play/lyrics/mark/add", data, create_option(&query, "")).await
}
