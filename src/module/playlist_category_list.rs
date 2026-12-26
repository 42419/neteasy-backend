//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_category_list.js`。
//! 歌单分类列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "cat": query.or("cat", json!("全部")),
        "limit": query.or("limit", json!(24)),
        "newStyle": true,
    }));
    request
        .request("/api/playlist/category/list", data, create_option(&query, ""))
        .await
}
