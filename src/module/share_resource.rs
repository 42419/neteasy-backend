//! 移植自 NeteaseCloudMusicApi 的 `module/share_resource.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option_with;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "type": query.or("type", json!("song")),
        "msg": query.or("msg", json!("")),
        "id": query.or("id", json!("")),
    }));
    request
        .request("/api/share/friends/resource", data, create_option_with(&query, "xeapi", "android"))
        .await
}
