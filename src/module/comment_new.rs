//! 移植自 NeteaseCloudMusicApi 的 `module/comment_new.js`。
use crate::util::config::{query_resource_type, resource_thread_id};
use crate::util::index::{js_number_to_json, js_number_to_string, js_number_value, Data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let rtype = query_resource_type(&query);
    let thread_id = resource_thread_id(&query, rtype, "id");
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
    let mut data = Data::new();
    data.insert("threadId".into(), thread_id);
    data.insert("pageNo".into(), page_no);
    data.insert("showInner".into(), query.or("showInner", json!(true)));
    data.insert("pageSize".into(), page_size);
    data.insert("cursor".into(), cursor);
    data.insert("sortType".into(), js_number_to_json(sort_type));
    request.request("/api/v2/resource/comments", data, create_option(&query, "")).await
}
