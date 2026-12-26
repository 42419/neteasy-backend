//! 移植自 NeteaseCloudMusicApi 的 `module/comment_reply.js`。
//! 回复评论（写操作；上游需要 checkToken）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query.get("type").and_then(resource_type).unwrap_or("undefined");
    let data = obj(json!({
        "threadId": format!("{rtype}{}", query.js("id")),
        "commentId": query.val("cid"),
        "content": query.val("content"),
        "resourceType": "0",
    }));
    request
        .request(
            "/api/v1/resource/comments/reply",
            data,
            crate::util::option::create_option_with(&query, "xeapi", "android"),
        )
        .await
}
