//! 移植自 NeteaseCloudMusicApi 的 `module/daily_signin.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "type": query.or("type", json!(0)) }));
    request.request("/api/point/dailyTask", data, create_option(&query, "")).await
}
