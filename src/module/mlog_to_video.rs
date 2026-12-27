//! 移植自 NeteaseCloudMusicApi 的 `module/mlog_to_video.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "mlogId": query.val("id") }));
    request
        .request("/api/mlog/video/convert/id", data, create_option(&query, "weapi"))
        .await
}
