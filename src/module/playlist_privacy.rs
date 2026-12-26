//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_privacy.js`。
//! 公开隐私歌单（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id"), "privacy": 0 }));
    request
        .request("/api/playlist/update/privacy", data, create_option(&query, ""))
        .await
}
