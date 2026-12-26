//! 移植自 NeteaseCloudMusicApi 的 `module/lbs_city_code.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "bizCode": query.or("bizCode", json!("")) }));
    request.request("/api/lbs/city/code", data, create_option(&query, "")).await
}
