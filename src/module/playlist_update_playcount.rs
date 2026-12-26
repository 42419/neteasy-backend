//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_update_playcount.js`。
//! 歌单打卡（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request
        .request("/api/playlist/update/playcount", data, create_option(&query, ""))
        .await
}
