//! 移植自 NeteaseCloudMusicApi 的 `module/comment_add.js`。
//! 发送评论（写操作；上游需要 checkToken）。
use crate::util::index::{obj, Data, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::{query_resource_type, resource_thread_id};
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query_resource_type(&query);
    let mut data = Data::new();
    data.insert("threadId".into(), resource_thread_id(&query, rtype, "id"));
    data.extend(obj(json!({
        "content": query.val("content"),
        "resourceType": "0",
        "expressionPicId": "-1",
        "bubbleId": "-1",
    })));
    request
        .request(
            "/api/resource/comments/add",
            data,
            crate::util::option::create_option_with(&query, "xeapi", "android"),
        )
        .await
}
