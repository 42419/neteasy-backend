//! 移植自 NeteaseCloudMusicApi 的 `module/send_playlist.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("playlist"),
        "type": "playlist",
        "msg": query.val("msg"),
        "userIds": format!("[{}]", query.js("user_ids")),
    }));
    request
        .request("/api/msg/private/send", data, create_option(&query, ""))
        .await
}
