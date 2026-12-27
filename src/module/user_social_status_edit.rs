//! 移植自 NeteaseCloudMusicApi 的 `module/user_social_status_edit.js`。
use crate::util::index::{obj, strip_null, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let content = strip_null(json!({
        "type": query.val("type"),
        "iconUrl": query.val("iconUrl"),
        "content": query.val("content"),
        "actionUrl": query.val("actionUrl"),
    }));
    let data = obj(json!({ "content": serde_json::to_string(&content).unwrap_or_default() }));
    request
        .request("/api/social/user/status/edit", data, create_option(&query, ""))
        .await
}
