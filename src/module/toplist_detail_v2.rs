//! 移植自 NeteaseCloudMusicApi 的 `module/toplist_detail_v2.js`。
//! 所有榜单内容摘要 v2。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/toplist/detail/v2", obj(json!({})), create_option(&query, "weapi"))
        .await
}
