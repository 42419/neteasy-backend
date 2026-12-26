//! 移植自 NeteaseCloudMusicApi 的 `module/broadcast_sub.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let cancel_collect = if query.get("t") == Some("1") { "false" } else { "true" };
    let data = obj(json!({
        "contentType": "BROADCAST",
        "contentId": query.val("id"),
        "cancelCollect": cancel_collect,
    }));
    request.request("/api/content/interact/collect", data, create_option(&query, "")).await
}
