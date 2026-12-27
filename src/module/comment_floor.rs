//! 移植自 NeteaseCloudMusicApi 的 `module/comment_floor.js`。
//! 楼层评论。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::{query_resource_type, resource_thread_id};
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query_resource_type(&query);
    let mut data = obj(json!({ "parentCommentId": query.val("parentCommentId") }));
    data.insert("threadId".into(), resource_thread_id(&query, rtype, "id"));
    data.insert("time".into(), query.or("time", json!(-1)));
    data.insert("limit".into(), query.or("limit", json!(20)));
    request
        .request("/api/resource/comment/floor/get", data, create_option(&query, "weapi"))
        .await
}
