//! 移植自 NeteaseCloudMusicApi 的 `module/search_suggest_mobile.js`。
//! 输入时的联想列表（移动端版，结果里带「听过」「热搜」「词」这类标签）。关键词用 `keyword`，也认 `keywords`。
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
    let data = obj(json!({ "keyword": keyword }));
    request.request("/api/search/suggest/keyword/get", data, create_option(&query, "weapi")).await
}
