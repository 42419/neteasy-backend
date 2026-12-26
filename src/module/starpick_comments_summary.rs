//! 移植自 NeteaseCloudMusicApi 的 `module/starpick_comments_summary.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let cursor = json!({
        "offset": 0,
        "blockCodeOrderList": ["HOMEPAGE_BLOCK_NEW_HOT_COMMENT"],
        "refresh": true,
    });
    let data = obj(json!({ "cursor": serde_json::to_string(&cursor).unwrap_or_default() }));
    request
        .request("/api/homepage/block/page", data, create_option(&query, ""))
        .await
}
