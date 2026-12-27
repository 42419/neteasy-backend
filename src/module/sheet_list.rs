//! 移植自 NeteaseCloudMusicApi 的 `module/sheet_list.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "abTest": query.or("ab", json!("b")),
    }));
    request.request("/api/music/sheet/list/v1", data, create_option(&query, "")).await
}
