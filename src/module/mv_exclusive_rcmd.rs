//! 移植自 NeteaseCloudMusicApi 的 `module/mv_exclusive_rcmd.js`。
//! 网易出品 MV。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "offset": query.or("offset", json!(0)),
        "limit": query.or("limit", json!(30)),
    }));
    request.request("/api/mv/exclusive/rcmd", data, create_option(&query, "")).await
}
