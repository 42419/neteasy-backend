//! 移植自 NeteaseCloudMusicApi 的 `module/comment_new.js`。
use crate::util::config::resource_type;
use crate::util::index::{js_number_to_json, js_number_to_string, js_number_value, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query.get("type").and_then(resource_type).map(|s| s.to_string());
    let thread_id = format!("{}{}", rtype.clone().unwrap_or_else(|| "undefined".into()), query.js("id"));
    let page_size = query.or("pageSize", json!(20));
    let page_no = query.or("pageNo", json!(1));
    let sort_raw = query
        .value("sortType")
        .map(|v| js_number_value(&v))
        .unwrap_or(f64::NAN);
    let mut sort_type = if sort_raw == 0.0 || sort_raw.is_nan() {
        99.0
    } else {
        sort_raw
    };
    if sort_type == 1.0 {
        sort_type = 99.0;
    }
    let offset = (js_number_value(&page_no) - 1.0) * js_number_value(&page_size);
    // 99：推荐，2：热度，3：时间
    let cursor: Value = if sort_type == 99.0 {
        js_number_to_json(offset)
    } else if sort_type == 2.0 {
        json!(format!("normalHot#{}", js_number_to_string(offset)))
    } else if sort_type == 3.0 {
        query.truthy_value("cursor").unwrap_or_else(|| json!("0"))
    } else {
        json!("")
    };
    let data = obj(json!({
        "threadId": thread_id,
        "pageNo": page_no,
        "showInner": query.or("showInner", json!(true)),
        "pageSize": page_size,
        "cursor": cursor,
        "sortType": js_number_to_json(sort_type),
    }));
    request.request("/api/v2/resource/comments", data, create_option(&query, "")).await
}
