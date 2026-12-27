//! 移植自 NeteaseCloudMusicApi 的 `module/ugc_artist_search.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "keyword": query.val("keyword"),
        "limit": query.or("limit", json!(40)),
    }));
    request
        .request("/api/rep/ugc/artist/search", data, create_option(&query, ""))
        .await
}
