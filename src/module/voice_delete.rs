//! 移植自 NeteaseCloudMusicApi 的 `module/voice_delete.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "ids": query.val("ids") }));
    request.request("/api/content/voice/delete", data, create_option(&query, "")).await
}
