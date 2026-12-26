//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_desc_update.js`。
//! 更新歌单描述（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "desc": query.val("desc"),
    }));
    request
        .request("/api/playlist/desc/update", data, create_option(&query, ""))
        .await
}
