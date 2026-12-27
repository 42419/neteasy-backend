//! 移植自 NeteaseCloudMusicApi 的 `module/fans_group_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let group_id = query
        .truthy_value("groupId")
        .or_else(|| query.truthy_value("id"))
        .unwrap_or_else(|| json!(""));
    let data = obj(json!({
        "groupId": group_id,
        "scene": query.or("scene", json!("")),
    }));
    request
        .request("/api/social/fansgroup/bff/detail/get", data, create_option(&query, "eapi"))
        .await
}
