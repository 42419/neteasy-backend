//! 移植自 NeteaseCloudMusicApi 的 `module/comment_video.js`。
//! 视频评论。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "rid": query.val("id"),
        "limit": query.or("limit", json!(20)),
        "offset": query.or("offset", json!(0)),
        "beforeTime": query.or("before", json!(0)),
    }));
    request
        .request(
            &format!("/api/v1/resource/comments/R_VI_62_{}", query.js("id")),
            data,
            create_option(&query, "weapi"),
        )
        .await
}
