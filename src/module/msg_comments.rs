//! 移植自 NeteaseCloudMusicApi 的 `module/msg_comments.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "beforeTime": query.or("before", json!("-1")),
        "limit": query.or("limit", json!(30)),
        "total": "true",
        "uid": query.val("uid"),
    }));
    let uri = format!("/api/v1/user/comments/{}", query.js("uid"));
    request.request(&uri, data, create_option(&query, "weapi")).await
}
