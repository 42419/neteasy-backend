//! 移植自 NeteaseCloudMusicApi 的 `module/artist_desc.js`。
//! 歌手介绍。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request.request("/api/artist/introduction", data, create_option(&query, "weapi")).await
}
