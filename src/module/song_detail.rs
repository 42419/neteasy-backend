//! 移植自 NeteaseCloudMusicApi 的 `module/song_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::request::Answer;
use serde_json::Value;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let Some(Value::String(raw)) = query.value("ids") else {
        // 上游 query.ids.split(...)：缺失/非字符串抛 TypeError，对外表现为 404。
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let ids: Vec<String> = raw.split(',').map(|s| s.trim().to_string()).collect();
    let c = format!(
        "[{}]",
        ids.iter().map(|id| format!("{{\"id\":{}}}", id)).collect::<Vec<_>>().join(",")
    );
    request.request("/api/v3/song/detail", obj(json!({ "c": c })), create_option(&query, "weapi")).await
}
