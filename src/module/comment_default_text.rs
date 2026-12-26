//! 移植自 NeteaseCloudMusicApi 的 `module/comment_default_text.js`。
//! 评论默认文案。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "threadId": query.val("threadId") }));
    request
        .request("/api/comment/default/text", data, create_option(&query, "weapi"))
        .await
}
