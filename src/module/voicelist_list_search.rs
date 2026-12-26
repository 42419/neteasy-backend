//! 移植自 NeteaseCloudMusicApi 的 `module/voicelist_list_search.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = obj(json!({
        "limit": query.or("limit", json!("200")),
        "offset": query.or("offset", json!("0")),
        "radioId": query.val("voiceListId"),
    }));
    for key in ["name", "displayStatus", "type", "voiceFeeType"] {
        let v = query
            .truthy(key)
            .map(|s| Value::String(s.to_string()))
            .unwrap_or(Value::Null);
        data.insert(key.to_string(), v);
    }
    request
        .request("/api/voice/workbench/voice/list", data, create_option(&query, ""))
        .await
}
