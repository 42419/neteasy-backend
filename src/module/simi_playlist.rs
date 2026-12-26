//! 移植自 NeteaseCloudMusicApi 的 `module/simi_playlist.js`。
//! 包含这首歌的相似歌单。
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
    request.request("/api/discovery/simiPlaylist", data, create_option(&query, "weapi")).await
}
