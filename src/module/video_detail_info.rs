//! 移植自 NeteaseCloudMusicApi 的 `module/video_detail_info.js`。
//! 视频点赞转发评论数数据。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "threadid": format!("R_VI_62_{}", query.js("vid")),
        "composeliked": true,
    }));
    request
        .request("/api/comment/commentthread/info", data, create_option(&query, "weapi"))
        .await
}
