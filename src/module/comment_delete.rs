//! 移植自 NeteaseCloudMusicApi 的 `module/comment_delete.js`。
//! 删除评论（写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query.get("type").and_then(resource_type).unwrap_or("undefined");
    let data = obj(json!({
        "commentId": query.val("cid"),
        "threadId": format!("{rtype}{}", query.js("id")),
    }));
    request
        .request(
            "/api/resource/comments/delete",
            data,
            crate::util::option::create_option_with(&query, "xeapi", ""),
        )
        .await
}
