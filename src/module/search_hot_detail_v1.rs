//! 移植自 NeteaseCloudMusicApi 的 `module/search_hot_detail_v1.js`。
//! 指定 ID 的热搜列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request
        .request("/api/search/pc/chart/detail", data, create_option(&query, "xeapi"))
        .await
}
