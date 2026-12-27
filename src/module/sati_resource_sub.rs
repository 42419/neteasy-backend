//! 移植自 NeteaseCloudMusicApi 的 `module/sati_resource_sub.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "cancel": query.or("cancel", json!(false)),
    }));
    request
        .request("/api/voice/sati/resource/sub", data, create_option(&query, ""))
        .await
}
