//! 移植自 NeteaseCloudMusicApi 的 `module/comment_hug_list.js`。
//! 抱抱评论列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::{query_resource_type_or_zero, resource_thread_id};
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query_resource_type_or_zero(&query);
    let thread_id = resource_thread_id(&query, rtype, "sid");
    let mut data = obj(json!({
        "targetUserId": query.val("uid"),
        "commentId": query.val("cid"),
        "cursor": query.or("cursor", json!("-1")),
    }));
    data.insert("threadId".into(), thread_id);
    data.insert("pageNo".into(), query.or("page", json!(1)));
    data.insert("idCursor".into(), query.or("idCursor", json!(-1)));
    data.insert("pageSize".into(), query.or("pageSize", json!(100)));
    request
        .request("/api/v2/resource/comments/hug/list", data, create_option(&query, ""))
        .await
}
