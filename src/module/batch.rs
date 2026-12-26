//! 移植自 NeteaseCloudMusicApi 的 `module/batch.js`。
use crate::util::index::{Data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Value;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = Data::new();
    for (key, value) in &query.params {
        if key.strip_prefix("/api").is_some_and(|rest| rest.starts_with('/')) {
            data.insert(key.clone(), Value::String(value.clone()));
        }
    }
    request.request("/api/batch", data, create_option(&query, "")).await
}
