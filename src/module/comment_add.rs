//! 移植自 NeteaseCloudMusicApi 的 `module/comment_add.js`。
//! 发送评论（写操作；上游需要 checkToken）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query.get("type").and_then(resource_type).unwrap_or("undefined");
    let data = obj(json!({
        "threadId": format!("{rtype}{}", query.js("id")),
        "content": query.val("content"),
        "resourceType": "0",
        "expressionPicId": "-1",
        "bubbleId": "-1",
    }));
    request
        .request(
            "/api/resource/comments/add",
            data,
            crate::util::option::create_option_with(&query, "xeapi", "android"),
        )
        .await
}
