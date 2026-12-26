//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_name_update.js`。
//! 更新歌单名（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "name": query.val("name"),
    }));
    request
        .request("/api/playlist/update/name", data, create_option(&query, ""))
        .await
}
