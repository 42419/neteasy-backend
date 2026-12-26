//! 移植自 NeteaseCloudMusicApi 的 `module/dj_difm_all_style_channel.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "sources": query.or("sources", json!("[0]")) }));
    request
        .request("/api/dj/difm/all/style/channel/v2", data, create_option(&query, ""))
        .await
}
