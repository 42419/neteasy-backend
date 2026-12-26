//! 移植自 NeteaseCloudMusicApi 的 `module/artist_detail.js`。
//! 艺人头部信息（头像、简介、粉丝数、是否已关注等）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request.request("/api/artist/head/info/get", data, create_option(&query, "")).await
}
