//! 移植自 NeteaseCloudMusicApi 的 `module/radio_fm_personal_mode.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "mode": query.val("mode"),
        "subMode": query.val("submode"),
        "limit": query.or("limit", json!(3)),
    }));
    request
        .request("/api/v1/radio/get", data, create_option(&query, ""))
        .await
}
