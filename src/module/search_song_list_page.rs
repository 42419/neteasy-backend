//! 移植自 NeteaseCloudMusicApi 的 `module/search_song_list_page.js`。
//! 搜索结果「单曲」标签页的数据（带标签、命中高亮）。关键词用 `keyword`，也认 `keywords`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：query.keyword || query.keywords || ''
    let keyword = query
        .truthy_value("keyword")
        .or_else(|| query.truthy_value("keywords"))
        .unwrap_or_else(|| json!(""));
    let data = obj(json!({
        "keyword": keyword,
        "limit": query.or("limit", json!(30)),
        "offset": query.or("offset", json!(0)),
        "scene": query.or("scene", json!("normal")),
    }));
    request.request("/api/search/song/list/page", data, create_option(&query, "weapi")).await
}
