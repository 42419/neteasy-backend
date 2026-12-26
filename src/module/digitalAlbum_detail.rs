//! 移植自 NeteaseCloudMusicApi 的 `module/digitalAlbum_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request
        .request("/api/vipmall/albumproduct/detail", data, create_option(&query, "weapi"))
        .await
}
