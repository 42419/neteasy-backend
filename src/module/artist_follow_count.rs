//! 移植自 NeteaseCloudMusicApi 的 `module/artist_follow_count.js`。
//! 歌手粉丝数量。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request.request("/api/artist/follow/count/get", data, create_option(&query, "weapi")).await
}
