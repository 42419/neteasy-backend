//! 移植自 NeteaseCloudMusicApi 的 `module/ad_listening_rights.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "entrance": "FREE_LISTEN_RN" }));
    request
        .request("/api/ad/homepage/free/tab/extend/v2", data, create_option(&query, "xeapi"))
        .await
}
