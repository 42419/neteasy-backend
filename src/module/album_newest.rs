//! 移植自 NeteaseCloudMusicApi 的 `module/album_newest.js`。
//! 最新专辑。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request.request("/api/discovery/newAlbum", obj(json!({})), create_option(&query, "weapi")).await
}
