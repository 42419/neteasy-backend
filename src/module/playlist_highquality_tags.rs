//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_highquality_tags.js`。
//! 精品歌单 tags。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/playlist/highquality/tags",
            obj(json!({})),
            create_option(&query, "weapi"),
        )
        .await
}
