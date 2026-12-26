//! 移植自 NeteaseCloudMusicApi 的 `module/video_category_list.js`。
//! 视频分类列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "offset": query.or("offset", json!(0)),
        "total": "true",
        "limit": query.or("limit", json!(99)),
    }));
    request
        .request("/api/cloudvideo/category/list", data, create_option(&query, "weapi"))
        .await
}
