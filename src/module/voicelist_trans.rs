//! 移植自 NeteaseCloudMusicApi 的 `module/voicelist_trans.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = obj(json!({
        "limit": query.or("limit", json!("200")),
        "offset": query.or("offset", json!("0")),
        "programId": query.or("programId", json!("0")),
        "position": query.or("position", json!("1")),
    }));
    data.insert(
        "radioId".into(),
        query.truthy("radioId").map(|s| Value::String(s.into())).unwrap_or(Value::Null),
    );
    request
        .request("/api/voice/workbench/radio/program/trans", data, create_option(&query, ""))
        .await
}
