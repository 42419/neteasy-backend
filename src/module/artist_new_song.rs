//! 移植自 NeteaseCloudMusicApi 的 `module/artist_new_song.js`。
//! 关注歌手的新歌。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(20)),
        "startTimestamp": query.or("before", json!(crate::util::index::now_ms() as i64)),
    }));
    request.request("/api/sub/artist/new/works/song/list", data, create_option(&query, "weapi")).await
}
