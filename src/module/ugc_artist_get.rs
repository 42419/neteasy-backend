//! 移植自 NeteaseCloudMusicApi 的 `module/ugc_artist_get.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "artistId": query.val("id") }));
    request.request("/api/rep/ugc/artist/get", data, create_option(&query, "")).await
}
