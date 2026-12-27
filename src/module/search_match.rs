//! 移植自 NeteaseCloudMusicApi 的 `module/search_match.js`。
//! 本地歌曲匹配音乐信息。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let persist_id = query.value("md5");
    let mut song = serde_json::Map::new();
    song.insert("title".into(), query.or("title", json!("")));
    song.insert("album".into(), query.or("album", json!("")));
    song.insert("artist".into(), query.or("artist", json!("")));
    song.insert("duration".into(), query.or("duration", json!(0)));
    if let Some(v) = persist_id {
        song.insert("persistId".into(), v);
    }
    let data = obj(json!({ "songs": json!([serde_json::Value::Object(song)]).to_string() }));
    request.request("/api/search/match/new", data, create_option(&query, "")).await
}
