//! 移植自 NeteaseCloudMusicApi 的 `module/event_forward.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "forwards": query.val("forwards"),
        "id": query.val("evId"),
        "eventUserId": query.val("uid"),
    }));
    request.request("/api/event/forward", data, create_option(&query, "")).await
}
