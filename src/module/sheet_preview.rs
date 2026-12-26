//! 移植自 NeteaseCloudMusicApi 的 `module/sheet_preview.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request
        .request("/api/music/sheet/preview/info", data, create_option(&query, ""))
        .await
}
