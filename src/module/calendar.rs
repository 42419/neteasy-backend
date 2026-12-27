//! 移植自 NeteaseCloudMusicApi 的 `module/calendar.js`。
use crate::util::index::{now_ms, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "startTime": query.or("startTime", json!(now_ms() as u64)),
        "endTime": query.or("endTime", json!(now_ms() as u64)),
    }));
    request.request("/api/mcalendar/detail", data, create_option(&query, "weapi")).await
}
