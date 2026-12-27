//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_delete.js`。
//! 删除歌单（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "ids": format!("[{}]", query.js("id")) }));
    request
        .request("/api/playlist/remove", data, create_option(&query, "weapi"))
        .await
}
