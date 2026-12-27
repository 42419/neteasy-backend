//! 移植自 NeteaseCloudMusicApi 的 `module/comment_report.js`。
//! 举报评论（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "threadId": format!("R_SO_4_{}", query.js("id")),
        "commentId": query.val("cid"),
        "reason": query.val("reason"),
    }));
    request
        .request("/api/report/reportcomment", data, create_option(&query, ""))
        .await
}
