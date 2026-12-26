//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_video_recent.js`。
//! 最近播放的视频歌单。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/playlist/video/recent",
            obj(json!({})),
            create_option(&query, "weapi"),
        )
        .await
}
