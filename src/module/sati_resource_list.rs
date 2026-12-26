//! 移植自 NeteaseCloudMusicApi 的 `module/sati_resource_list.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "tag": query.val("tag"), "firstQuery": false }));
    request
        .request("/api/voice/sati/resource/list", data, create_option(&query, ""))
        .await
}
