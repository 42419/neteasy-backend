//! 移植自 NeteaseCloudMusicApi 的 `module/video_group_list.js`。
//! 视频标签列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/cloudvideo/group/list", obj(json!({})), create_option(&query, "weapi"))
        .await
}
