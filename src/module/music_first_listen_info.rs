//! 移植自 NeteaseCloudMusicApi 的 `module/music_first_listen_info.js`。
//! 你第一次听这首歌的信息（日期等）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/content/activity/music/first/listen/info", data, create_option(&query, "")).await
}
