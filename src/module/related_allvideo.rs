//! 移植自 NeteaseCloudMusicApi 的 `module/related_allvideo.js`。
//! 相关视频。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let id = query.js("id");
    let is_num = !id.is_empty() && id.chars().all(|c| c.is_ascii_digit());
    let data = obj(json!({
        "id": query.val("id"),
        "type": if is_num { 0 } else { 1 },
    }));
    request
        .request(
            "/api/cloudvideo/v1/allvideo/rcmd",
            data,
            create_option(&query, "weapi"),
        )
        .await
}
