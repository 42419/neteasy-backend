//! 移植自 NeteaseCloudMusicApi 的 `module/yunbei_rcmd_song_history.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let page = json!({
        "size": query.or("size", json!(20)),
        "cursor": query.or("cursor", json!("")),
    });
    let data = obj(json!({ "page": serde_json::to_string(&page).unwrap_or_default() }));
    request
        .request("/api/yunbei/rcmd/song/history/list", data, create_option(&query, "weapi"))
        .await
}
