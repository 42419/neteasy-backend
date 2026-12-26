//! 移植自 NeteaseCloudMusicApi 的 `module/fanscenter_trend_list.js`。
use crate::util::index::{now_ms, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let now = now_ms() as u64;
    let data = obj(json!({
        "startTime": query.or("startTime", json!(now.saturating_sub(7 * 24 * 3600 * 1000))),
        "endTime": query.or("endTime", json!(now)),
        "type": query.or("type", json!(0)),
    }));
    request.request("/api/fanscenter/trend/list", data, create_option(&query, "")).await
}
