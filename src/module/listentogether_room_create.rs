//! 移植自 NeteaseCloudMusicApi 的 `module/listentogether_room_create.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "refer": "songplay_more" }));
    request
        .request("/api/listen/together/room/create", data, create_option(&query, ""))
        .await
}
