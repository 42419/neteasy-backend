//! 移植自 NeteaseCloudMusicApi 的 `module/comment_delete.js`。
//! 删除评论（写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::{query_resource_type, resource_thread_id};
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query_resource_type(&query);
    let mut data = obj(json!({ "commentId": query.val("cid") }));
    data.insert("threadId".into(), resource_thread_id(&query, rtype, "id"));
    request
        .request(
            "/api/resource/comments/delete",
            data,
            crate::util::option::create_option_with(&query, "xeapi", ""),
        )
        .await
}
