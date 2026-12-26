//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_update.js`。
//! 编辑歌单（描述/标签/名称，写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let id = query.js("id");
    let desc = query.truthy("desc").unwrap_or("");
    let tags = query.truthy("tags").unwrap_or("");
    let name = query.js("name");
    let data = obj(json!({
        "/api/playlist/desc/update": format!(r#"{{"id":{id},"desc":"{desc}"}}"#),
        "/api/playlist/tags/update": format!(r#"{{"id":{id},"tags":"{tags}"}}"#),
        "/api/playlist/update/name": format!(r#"{{"id":{id},"name":"{name}"}}"#),
    }));
    request.request("/api/batch", data, create_option(&query, "")).await
}
