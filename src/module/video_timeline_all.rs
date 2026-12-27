//! 移植自 NeteaseCloudMusicApi 的 `module/video_timeline_all.js`。
//! 全部视频列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "groupId": 0,
        "offset": query.or("offset", json!(0)),
        "need_preview_url": "true",
        "total": true,
    }));
    request
        .request("/api/videotimeline/otherclient/get", data, create_option(&query, "weapi"))
        .await
}
