//! 移植自 NeteaseCloudMusicApi 的 `module/ugc_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "auditStatus": query.or("auditStatus", json!("")),
        "limit": query.or("limit", json!(10)),
        "offset": query.or("offset", json!(0)),
        "order": query.or("order", json!("desc")),
        "sortBy": query.or("sortBy", json!("createTime")),
        "type": query.or("type", json!(1)),
    }));
    request.request("/api/rep/ugc/detail", data, create_option(&query, "weapi")).await
}
