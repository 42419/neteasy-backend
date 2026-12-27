//! 移植自 NeteaseCloudMusicApi 的 `module/voicelist_trans.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = obj(json!({
        "limit": query.or("limit", json!("200")),
        "offset": query.or("offset", json!("0")),
    }));
    let radio = query
        .truthy("radioId")
        .map(|s| Value::String(s.into()))
        .unwrap_or(Value::Null);
    // 上游 radioId 为 `|| null`：缺省/空串时显式发送 null，而不是省略字段
    data.insert("radioId".into(), radio);
    data.insert("programId".into(), query.or("programId", json!("0")));
    data.insert("position".into(), query.or("position", json!("1")));
    request
        .request("/api/voice/workbench/radio/program/trans", data, create_option(&query, ""))
        .await
}
