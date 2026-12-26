//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_detail_rcmd_get.js`。
//! 相关歌单推荐。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "scene": "playlist_head",
        "playlistId": query.val("id"),
        "newStyle": "true",
    }));
    request
        .request("/api/playlist/detail/rcmd/get", data, create_option(&query, ""))
        .await
}
