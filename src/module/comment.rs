//! 移植自 NeteaseCloudMusicApi 的 `module/comment.js`。
//! 发送、删除、回复评论（按 t：1 发送/0 删除/2 回复，写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let action = match query.get("t") {
        Some("1") => "add",
        Some("0") => "delete",
        Some("2") => "reply",
        _ => "undefined",
    };
    let rtype = query.get("type").and_then(resource_type).unwrap_or("undefined");
    let mut data = obj(json!({ "threadId": format!("{rtype}{}", query.js("id")) }));
    if rtype == "A_EV_2_" {
        match query.val("threadId") {
            Some(v) => { data.insert("threadId".into(), v); }
            None => { data.remove("threadId"); }
        }
    }
    let set = |data: &mut serde_json::Map<String, serde_json::Value>, key: &str, v: Option<serde_json::Value>| {
        match v {
            Some(v) => { data.insert(key.into(), v); }
            None => { data.remove(key); }
        }
    };
    match action {
        "add" => set(&mut data, "content", query.val("content")),
        "delete" => set(&mut data, "commentId", query.val("commentId")),
        "reply" => {
            set(&mut data, "commentId", query.val("commentId"));
            set(&mut data, "content", query.val("content"));
        }
        _ => {}
    }
    request
        .request(
            &format!("/api/resource/comments/{action}"),
            data,
            crate::util::option::create_option_with(&query, "eapi", "android"),
        )
        .await
}
