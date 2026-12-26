//! 移植自 NeteaseCloudMusicApi 的 `module/banner_v3.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "clientType": query.or("clientType", json!("android")) }));
    request.request("/api/banner/get/v3", data, create_option(&query, "weapi")).await
}
