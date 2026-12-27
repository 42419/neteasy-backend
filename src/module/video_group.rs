//! 移植自 NeteaseCloudMusicApi 的 `module/video_group.js`。
//! 视频标签/分类下的视频。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "groupId": query.val("id"),
        "offset": query.or("offset", json!(0)),
        "need_preview_url": "true",
        "total": true,
    }));
    request
        .request(
            "/api/videotimeline/videogroup/otherclient/get",
            data,
            create_option(&query, "weapi"),
        )
        .await
}
