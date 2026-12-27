//! 移植自 NeteaseCloudMusicApi 的 `module/toplist_detail.js`。
//! 所有榜单内容摘要。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/toplist/detail", obj(json!({})), create_option(&query, "weapi"))
        .await
}
