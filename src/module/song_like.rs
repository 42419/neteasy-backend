//! 移植自 NeteaseCloudMusicApi 的 `module/song_like.js`。
//! 喜欢/取消喜欢歌曲（写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

fn build_data(query: &Query) -> crate::util::index::Data {
    let like = match query.raw_body.get("like") {
        Some(v) => !matches!(v, Value::Bool(false))
            && !matches!(v, Value::String(s) if s == "false" || s == "0")
            && !matches!(v, Value::Number(n) if n.as_f64() == Some(0.0)),
        None => !matches!(query.get("like"), Some("false") | Some("0")),
    };
    let mut data = obj(json!({ "like": like }));
    // 上游 `trackId: query.id`：字段缺失是 undefined（JSON.stringify 省略），显式 null 要保留。
    if let Some(id) = query.value("id") {
        data.insert("trackId".into(), id);
    }
    // 上游 `query.uid !== undefined`：显式 null 也会保留
    if let Some(uid) = query.value("uid") {
        data.insert("userid".into(), uid);
    }
    // 上游直接赋值 query.userActionMap / query.sceneParams，保留 JSON 原生对象/数组
    if let Some(v) = query.truthy_value("userActionMap") {
        data.insert("userActionMap".into(), v);
    }
    if let Some(v) = query.truthy_value("sceneParams") {
        data.insert("sceneParams".into(), v);
    }
    data
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = build_data(&query);
    request
        .request(
            "/api/song/like",
            data,
            crate::util::option::create_option_with(&query, "eapi", "android"),
        )
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_body_objects_keep_native_types() {
        let mut q = Query::default();
        q.raw_body.insert("userActionMap".into(), json!({"a": 1, "b": [2]}));
        q.raw_body.insert("sceneParams".into(), json!({"scene": "play"}));
        q.raw_body.insert("uid".into(), Value::Null);
        q.raw_body.insert("id".into(), Value::Null);
        q.params.insert("userActionMap".into(), q.raw_body["userActionMap"].to_string());
        q.params.insert("sceneParams".into(), q.raw_body["sceneParams"].to_string());
        let data = build_data(&q);
        assert_eq!(data["userActionMap"], json!({"a": 1, "b": [2]}));
        assert_eq!(data["sceneParams"], json!({"scene": "play"}));
        assert_eq!(data["userid"], Value::Null);
        assert_eq!(data["trackId"], Value::Null);
    }

    #[test]
    fn like_follows_js_array_includes_semantics() {
        for (raw, want) in [
            (json!(false), false),
            (json!(0), false),
            (json!("false"), false),
            (json!("0"), false),
            (json!(null), true),
            (json!(1), true),
            (json!("true"), true),
        ] {
            let mut q = Query::default();
            q.raw_body.insert("like".into(), raw.clone());
            q.params.insert("like".into(), crate::util::index::js_string(&raw));
            assert_eq!(build_data(&q)["like"], want, "like={raw}");
        }
    }
}
