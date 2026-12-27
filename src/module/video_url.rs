//! 移植自 NeteaseCloudMusicApi 的 `module/video_url.js`。
//! 视频链接。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "ids": format!("[\"{}\"]", query.js("id")),
        "resolution": query.or("res", json!(1080)),
    }));
    request
        .request("/api/cloudvideo/playurl", data, create_option(&query, "weapi"))
        .await
}
