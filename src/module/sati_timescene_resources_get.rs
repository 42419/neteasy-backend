//! 移植自 NeteaseCloudMusicApi 的 `module/sati_timescene_resources_get.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "firstQuery": false }));
    request
        .request("/api/voice/sati/timescene/resources/get", data, create_option(&query, ""))
        .await
}
