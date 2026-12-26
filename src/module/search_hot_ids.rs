//! 移植自 NeteaseCloudMusicApi 的 `module/search_hot_ids.js`。
//! 热搜列表 ID 获取。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/search/pc/chart/list", obj(json!({})), create_option(&query, "xeapi"))
        .await
}
