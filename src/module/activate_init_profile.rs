//! 移植自 NeteaseCloudMusicApi 的 `module/activate_init_profile.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "nickname": query.val("nickname") }));
    request.request("/api/activate/initProfile", data, create_option(&query, "")).await
}
