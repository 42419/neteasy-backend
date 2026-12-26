//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_create.js`。
//! 创建歌单（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "name": query.val("name"),
        "privacy": query.or("privacy", json!("0")),
        "type": query.or("type", json!("NORMAL")),
    }));
    request
        .request("/api/playlist/create", data, create_option(&query, "weapi"))
        .await
}
