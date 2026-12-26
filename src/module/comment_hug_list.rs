//! 移植自 NeteaseCloudMusicApi 的 `module/comment_hug_list.js`。
//! 抱抱评论列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query
        .get("type")
        .filter(|s| !s.is_empty())
        .unwrap_or("0")
        .to_string();
    let rtype = resource_type(&rtype).unwrap_or("undefined");
    let thread_id = format!("{rtype}{}", query.js("sid"));
    let data = obj(json!({
        "targetUserId": query.val("uid"),
        "commentId": query.val("cid"),
        "cursor": query.or("cursor", json!("-1")),
        "threadId": thread_id,
        "pageNo": query.or("page", json!(1)),
        "idCursor": query.or("idCursor", json!(-1)),
        "pageSize": query.or("pageSize", json!(100)),
    }));
    request
        .request("/api/v2/resource/comments/hug/list", data, create_option(&query, ""))
        .await
}
