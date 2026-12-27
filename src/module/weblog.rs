//! 移植自 NeteaseCloudMusicApi 的 `module/weblog.js`。
use crate::util::index::{js_value_truthy, Data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Value;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：`query.data || {}`，原值直接交给 request；非对象（query 字符串、JSON 字符串/
    // 数字/布尔/数组）也会照样发请求，weapi 会把原值 JSON.stringify 后加密。
    let data_value = match query.value("data") {
        Some(v) if js_value_truthy(&v) => v,
        _ => Value::Object(Data::new().into_iter().collect()),
    };
    request
        .request_value("/api/feedback/weblog", data_value, create_option(&query, "weapi"))
        .await
}
