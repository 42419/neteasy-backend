//! 移植自 NeteaseCloudMusicApi 的 `module/comment_like.js`。
use crate::util::config::resource_type;
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let t = if query.js_loose_eq_int("t", 1.0) { "like" } else { "unlike" };
    let rtype = query.get("type").and_then(resource_type);
    let mut data = obj(json!({
        "threadId": format!("{}{}", rtype.unwrap_or("undefined"), query.js("id")),
        "commentId": query.val("cid"),
    }));
    if rtype == Some("A_EV_2_") {
        // 动态：用请求里的 threadId；没传时和 JS 的 undefined 一样，字段不出现
        match query.value("threadId") {
            Some(v) => data.insert("threadId".into(), v),
            None => data.remove("threadId"),
        };
    }
    request.request(&format!("/api/v1/comment/{t}"), data, create_option(&query, "weapi")).await
}
