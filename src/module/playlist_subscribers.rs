//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_subscribers.js`。
//! 歌单收藏者。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "limit": query.or("limit", json!(20)),
        "offset": query.or("offset", json!(0)),
    }));
    request
        .request("/api/playlist/subscribers", data, create_option(&query, ""))
        .await
}
