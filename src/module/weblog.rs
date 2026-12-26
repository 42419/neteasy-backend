//! 移植自 NeteaseCloudMusicApi 的 `module/weblog.js`。
use crate::util::index::{Data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Value;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data: Data = query
        .get("data")
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .and_then(|v| match v {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default();
    request
        .request("/api/feedback/weblog", data, create_option(&query, "weapi"))
        .await
}
