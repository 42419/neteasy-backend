//! 移植自 NeteaseCloudMusicApi 的 `module/voice_lyric.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "programId": query.val("id") }));
    request.request("/api/voice/lyric/get", data, create_option(&query, "")).await
}
