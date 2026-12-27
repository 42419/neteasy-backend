//! 移植自 NeteaseCloudMusicApi 的 `module/comment_like.js`。
use crate::util::config::{query_resource_type, resource_thread_id};
use crate::util::index::{obj, Data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let t = if query.js_loose_eq_int("t", 1.0) { "like" } else { "unlike" };
    let rtype = query_resource_type(&query);
    let mut data = Data::new();
    data.insert("threadId".into(), resource_thread_id(&query, rtype, "id"));
    data.extend(obj(json!({ "commentId": query.val("cid") })));
    if rtype == Some("A_EV_2_") {
        // 动态：用请求里的 threadId；没传时和 JS 的 undefined 一样，字段不出现
        match query.value("threadId") {
            Some(v) => data.insert("threadId".into(), v),
            None => data.remove("threadId"),
        };
    }
    request.request(&format!("/api/v1/comment/{t}"), data, create_option(&query, "weapi")).await
}
