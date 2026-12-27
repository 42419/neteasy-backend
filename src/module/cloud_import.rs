//! 移植自 NeteaseCloudMusicApi 的 `module/cloud_import.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(mut query: Query, request: &Request) -> AnswerResult {
    let id_value = query.truthy_value("id").unwrap_or_else(|| json!(-2));
    if query.truthy("artist").is_none() {
        query.params.insert("artist".into(), "未知".into());
        query.raw_body.insert("artist".into(), json!("未知"));
    }
    if query.truthy("album").is_none() {
        query.params.insert("album".into(), "未知".into());
        query.raw_body.insert("album".into(), json!("未知"));
    }
    let check_song = crate::util::index::strip_null(json!({
        "md5": query.val("md5"),
        "songId": id_value,
        "bitrate": query.val("bitrate"),
        "fileSize": query.val("fileSize"),
    }));
    let check_data = obj(json!({
        "uploadType": 0,
        "songs": serde_json::to_string(&json!([check_song])).unwrap_or_default(),
    }));
    let res = request
        .request("/api/cloud/upload/check/v2", check_data, create_option(&query, ""))
        .await?;
    // res.body.data[0].songId：data 或 data[0] 缺失/null 时 JS 会抛 TypeError → 404。
    let first = res
        .body
        .get("data")
        .and_then(Value::as_array)
        .and_then(|a| a.first());
    let song_id = match first {
        None | Some(Value::Null) => return Err(crate::util::request::Answer::new(500, Value::Null, vec![])),
        Some(v) => v.get("songId").cloned().unwrap_or(Value::Null),
    };
    let import_song = crate::util::index::strip_null(json!({
        "songId": song_id,
        "bitrate": query.val("bitrate"),
        "song": query.val("song"),
        "artist": query.val("artist"),
        "album": query.val("album"),
        "fileName": format!("{}.{}", query.js("song"), query.js("fileType")),
    }));
    let import_data = obj(json!({
        "uploadType": 0,
        "songs": serde_json::to_string(&json!([import_song])).unwrap_or_default(),
    }));
    request
        .request("/api/cloud/user/song/import", import_data, create_option(&query, ""))
        .await
}
