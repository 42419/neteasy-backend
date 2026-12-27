//! 移植自 NeteaseCloudMusicApi 的 `module/comment.js`。
//! 发送、删除、回复评论（按 t：1 发送/0 删除/2 回复，写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;
use crate::util::config::resource_type;
use crate::util::index::Data;

fn build(query: &Query) -> (&'static str, Data) {
    let action = match query.get("t") {
        Some("1") => "add",
        Some("0") => "delete",
        Some("2") => "reply",
        _ => "undefined",
    };
    let rtype = query
        .get("type")
        .and_then(resource_type)
        .unwrap_or("undefined");
    let mut data = obj(json!({ "threadId": format!("{rtype}{}", query.js("id")) }));
    if rtype == "A_EV_2_" {
        match query.value("threadId") {
            Some(v) => {
                data.insert("threadId".into(), v);
            }
            None => {
                data.remove("threadId");
            }
        }
    }
    let set = |data: &mut serde_json::Map<String, serde_json::Value>,
               key: &str,
               v: Option<serde_json::Value>| match v {
        Some(v) => {
            data.insert(key.into(), v);
        }
        None => {
            data.remove(key);
        }
    };
    match action {
        "add" => set(&mut data, "content", query.value("content")),
        "delete" => set(&mut data, "commentId", query.value("commentId")),
        "reply" => {
            set(&mut data, "commentId", query.value("commentId"));
            set(&mut data, "content", query.value("content"));
        }
        _ => {}
    }
    (action, data)
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let (action, data) = build(&query);
    request
        .request(
            &format!("/api/resource/comments/{action}"),
            data,
            crate::util::option::create_option_with(&query, "eapi", "android"),
        )
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn explicit_json_null_is_kept_and_missing_fields_are_omitted() {
        let mut q = Query::default();
        q.params.insert("t".into(), "1".into());
        q.params.insert("type".into(), "0".into());
        q.raw_body.insert("id".into(), Value::Null);
        q.raw_body.insert("content".into(), Value::Null);
        q.params.insert("id".into(), "null".into());
        q.params.insert("content".into(), "null".into());
        let (action, data) = build(&q);
        assert_eq!(action, "add");
        assert_eq!(data["threadId"], "R_SO_4_null");
        assert_eq!(data["content"], Value::Null);

        let mut q = Query::default();
        q.params.insert("t".into(), "1".into());
        q.params.insert("type".into(), "0".into());
        q.params.insert("id".into(), "1".into());
        let (_, data) = build(&q);
        assert!(!data.contains_key("content"));

        let mut q = Query::default();
        q.params.insert("t".into(), "2".into());
        q.params.insert("type".into(), "6".into());
        q.params.insert("id".into(), "1".into());
        q.raw_body.insert("threadId".into(), Value::Null);
        q.raw_body.insert("commentId".into(), Value::Null);
        q.raw_body.insert("content".into(), Value::Null);
        let (_, data) = build(&q);
        assert_eq!(data["threadId"], Value::Null);
        assert_eq!(data["commentId"], Value::Null);
        assert_eq!(data["content"], Value::Null);
    }
}
