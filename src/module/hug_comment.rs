//! 移植自 NeteaseCloudMusicApi 的 `module/hug_comment.js`。
use crate::util::config::{query_resource_type_or_zero, resource_thread_id};
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query_resource_type_or_zero(&query);
    let thread_id = resource_thread_id(&query, rtype, "sid");
    let mut data = obj(json!({
        "targetUserId": query.val("uid"),
        "commentId": query.val("cid"),
    }));
    data.insert("threadId".into(), thread_id);
    request
        .request("/api/v2/resource/comments/hug/listener", data, create_option(&query, ""))
        .await
}
