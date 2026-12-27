//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_track_delete.js`。
//! 从歌单删除歌曲（写操作）。
use crate::util::index::{js_value_truthy, obj, Query};
use crate::util::request::Answer;
use serde_json::Value;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：query.ids = query.ids || ''; 再 query.ids.split(',')。
    // falsy（缺失/null/false/0/空串）当作空串；truthy 非字符串抛 TypeError -> 404。
    let ids_owned: String = match query.value("ids") {
        None => String::new(),
        Some(v) if !js_value_truthy(&v) => String::new(),
        Some(Value::String(s)) => s,
        Some(_) => return Err(Answer::new(500, Value::Null, vec![])),
    };
    let tracks: Vec<serde_json::Value> = ids_owned
        .split(',')
        .map(|item| json!({ "type": 3, "id": item }))
        .collect();
    let data = obj(json!({
        "id": query.val("id"),
        "tracks": serde_json::Value::Array(tracks).to_string(),
    }));
    request
        .request("/api/playlist/track/delete", data, create_option(&query, "weapi"))
        .await
}
