//! 移植自 NeteaseCloudMusicApi 的 `module/listentogether_accept.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "refer": "inbox_invite",
        "roomId": query.val("roomId"),
        "inviterId": query.val("inviterId"),
    }));
    request
        .request("/api/listen/together/play/invitation/accept", data, create_option(&query, ""))
        .await
}
