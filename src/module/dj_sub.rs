//! 移植自 NeteaseCloudMusicApi 的 `module/dj_sub.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let t_is_one = query.js_loose_eq_int("t", 1.0);
    let t = if t_is_one { "sub" } else { "unsub" };
    let data = obj(json!({ "id": query.val("rid") }));
    let uri = format!("/api/djradio/{t}");
    request.request(&uri, data, create_option(&query, "weapi")).await
}
