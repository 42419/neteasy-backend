//! 移植自 NeteaseCloudMusicApi 的 `module/batch.js`。
use crate::util::index::{Data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Value;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = Data::new();
    for (key, value) in &query.params {
        if key.strip_prefix("/api").is_some_and(|rest| rest.starts_with('/')) {
            // JSON body 里 /api/... 的嵌套对象/数组/数字保留原始类型
            let v = query
                .raw_body
                .get(key)
                .cloned()
                .unwrap_or_else(|| Value::String(value.clone()));
            data.insert(key.clone(), v);
        }
    }
    request.request("/api/batch", data, create_option(&query, "")).await
}
