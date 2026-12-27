//! 移植自 NeteaseCloudMusicApi 的 `module/fans_group_feed_recommend.js`。
use crate::util::index::{js_string, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let group_id = query
        .truthy_value("fansGroupId")
        .or_else(|| query.truthy_value("groupId"))
        .unwrap_or_else(|| json!(""));
    let size = query.or("size", json!(10));
    let data = obj(json!({
        "artistSelf": query.or("artistSelf", json!("0")),
        "fansGroupId": group_id,
        "cursor": query.or("cursor", json!("0")),
        "size": js_string(&size),
    }));
    request
        .request("/api/fans/group/feed/recommend/get", data, create_option(&query, "eapi"))
        .await
}
