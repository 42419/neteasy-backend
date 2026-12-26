//! 移植自 NeteaseCloudMusicApi 的 `module/thinktank_audit_resource_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "type": query.or("type", json!("4")) }));
    request
        .request("/api/thinktank/audit/resource/detail", data, create_option(&query, "eapi"))
        .await
}
