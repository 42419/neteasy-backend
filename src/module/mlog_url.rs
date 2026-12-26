//! 移植自 NeteaseCloudMusicApi 的 `module/mlog_url.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "resolution": query.or("res", json!(1080)),
        "type": 1,
    }));
    request.request("/api/mlog/detail/v1", data, create_option(&query, "weapi")).await
}
