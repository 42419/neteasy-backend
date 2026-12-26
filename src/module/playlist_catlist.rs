//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_catlist.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({}));
    request.request("/api/playlist/catalogue", data, create_option(&query, "eapi")).await
}
