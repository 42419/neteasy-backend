//! 移植自 NeteaseCloudMusicApi 的 `module/mv_detail.js`。
//! MV 详情。注意参数名是 `mvid`（不是 `id`）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("mvid") }));
    request.request("/api/v1/mv/detail", data, create_option(&query, "weapi")).await
}
