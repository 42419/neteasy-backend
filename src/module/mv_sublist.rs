//! 移植自 NeteaseCloudMusicApi 的 `module/mv_sublist.js`。
//! 收藏的 MV / 视频。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(25)),
        "offset": query.or("offset", json!(0)),
        "total": true,
    }));
    request.request("/api/cloudvideo/allvideo/sublist", data, create_option(&query, "weapi")).await
}
