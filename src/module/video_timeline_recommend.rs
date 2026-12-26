//! 移植自 NeteaseCloudMusicApi 的 `module/video_timeline_recommend.js`。
//! 推荐视频。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "offset": query.or("offset", json!(0)),
        "filterLives": "[]",
        "withProgramInfo": "true",
        "needUrl": "1",
        "resolution": "480",
    }));
    request
        .request("/api/videotimeline/get", data, create_option(&query, "weapi"))
        .await
}
