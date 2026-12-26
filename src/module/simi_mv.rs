//! 移植自 NeteaseCloudMusicApi 的 `module/simi_mv.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "mvid": query.val("mvid") }));
    request.request("/api/discovery/simiMV", data, create_option(&query, "weapi")).await
}
