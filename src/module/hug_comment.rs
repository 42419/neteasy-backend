//! 移植自 NeteaseCloudMusicApi 的 `module/hug_comment.js`。
use crate::util::config::resource_type;
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // query.type || 0：空串/缺失都走 "0"
    let ty = query.truthy("type").unwrap_or("0");
    let rtype = resource_type(ty).unwrap_or("undefined");
    let thread_id = format!("{rtype}{}", query.js("sid"));
    let data = obj(json!({
        "targetUserId": query.val("uid"),
        "commentId": query.val("cid"),
        "threadId": thread_id,
    }));
    request
        .request("/api/v2/resource/comments/hug/listener", data, create_option(&query, ""))
        .await
}
