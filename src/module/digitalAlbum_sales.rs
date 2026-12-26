//! 移植自 NeteaseCloudMusicApi 的 `module/digitalAlbum_sales.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "albumIds": query.val("ids") }));
    request
        .request("/api/vipmall/albumproduct/album/query/sales", data, create_option(&query, "weapi"))
        .await
}
