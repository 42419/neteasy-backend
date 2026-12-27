//! 移植自 NeteaseCloudMusicApi 的 `module/thinktank_audit_resource_update.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    if query.truthy("taskId").is_none() || query.truthy("judgement").is_none() {
        return Err(Answer::new(400, json!({ "code": 400, "message": "参数不足" }), vec![]));
    }
    let data = obj(json!({
        "type": query.or("type", json!("4")),
        "taskId": query.val("taskId"),
        "judgement": query.val("judgement"),
    }));
    request
        .request("/api/thinktank/audit/resource/update", data, create_option(&query, "eapi"))
        .await
}
