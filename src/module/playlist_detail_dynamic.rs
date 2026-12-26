//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_detail_dynamic.js`。
//! 歌单动态信息。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "n": 100000,
        "s": query.or("s", json!(8)),
    }));
    request
        .request("/api/playlist/detail/dynamic", data, create_option(&query, ""))
        .await
}
