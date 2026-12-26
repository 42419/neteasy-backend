//! 移植自 NeteaseCloudMusicApi 的 `module/personalized_privatecontent_list.js`。
//! 独家放送列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "offset": query.or("offset", json!(0)),
        "total": "true",
        "limit": query.or("limit", json!(60)),
    }));
    request
        .request("/api/v2/privatecontent/list", data, create_option(&query, "weapi"))
        .await
}
