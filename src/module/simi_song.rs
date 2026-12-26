//! 移植自 NeteaseCloudMusicApi 的 `module/simi_song.js`。
//! 相似歌曲。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "songid": query.val("id"),
        "limit": query.or("limit", json!(50)),
        "offset": query.or("offset", json!(0)),
    }));
    request.request("/api/v1/discovery/simiSong", data, create_option(&query, "weapi")).await
}
