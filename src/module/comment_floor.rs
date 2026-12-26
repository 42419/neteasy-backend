//! 移植自 NeteaseCloudMusicApi 的 `module/comment_floor.js`。
//! 楼层评论。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query.get("type").and_then(resource_type).unwrap_or("undefined");
    let data = obj(json!({
        "parentCommentId": query.val("parentCommentId"),
        "threadId": format!("{rtype}{}", query.js("id")),
        "time": query.or("time", json!(-1)),
        "limit": query.or("limit", json!(20)),
    }));
    request
        .request("/api/resource/comment/floor/get", data, create_option(&query, "weapi"))
        .await
}
