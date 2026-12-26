//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_import_name_task_create.js`。
//! 歌单导入-元数据/文字/链接导入。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

/// 对应 JS 的 `encodeURI`：保留 URI 保留字符，其余按 UTF-8 百分号编码。
fn encode_uri(s: &str) -> String {
    use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
    const SET: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b';').remove(b',').remove(b'/').remove(b'?').remove(b':').remove(b'@')
        .remove(b'&').remove(b'=').remove(b'+').remove(b'$').remove(b'-').remove(b'_')
        .remove(b'.').remove(b'!').remove(b'~').remove(b'*').remove(b'\'').remove(b'(')
        .remove(b')').remove(b'#');
    utf8_percent_encode(s, SET).to_string()
}
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = obj(json!({ "importStarPlaylist": query.or("importStarPlaylist", json!(false)) }));
    if let Some(local) = query.truthy("local") {
        let parsed: serde_json::Value = serde_json::from_str(local)
            .map_err(|e| crate::util::request::Answer::error(500, e.to_string()))?;
        let songs: Vec<serde_json::Value> = parsed
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|e| {
                        let mut m = serde_json::Map::new();
                        if let Some(v) = e.get("name") { m.insert("songName".into(), v.clone()); }
                        if let Some(v) = e.get("artist") { m.insert("artistName".into(), v.clone()); }
                        if let Some(v) = e.get("album") { m.insert("albumName".into(), v.clone()); }
                        serde_json::Value::Object(m)
                    })
                    .collect()
            })
            .unwrap_or_default();
        data.insert("multiSongs".into(), json!(serde_json::Value::Array(songs).to_string()));
    } else {
        let playlist_name = query.truthy("playlistName").unwrap_or("导入音乐").to_string();
        let mut songs = String::new();
        if let Some(text) = query.truthy("text") {
            let url = encode_uri(&format!("rpc://playlist/import?text={text}"));
            songs = json!([{ "name": playlist_name, "type": "", "url": url }]).to_string();
        }
        if let Some(link) = query.truthy("link") {
            let parsed: serde_json::Value = serde_json::from_str(link)
                .map_err(|e| crate::util::request::Answer::error(500, e.to_string()))?;
            let list: Vec<serde_json::Value> = parsed
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|e| {
                            let url = encode_uri(crate::util::index::js_string(e).as_str());
                            json!({ "name": playlist_name, "type": "", "url": url })
                        })
                        .collect()
                })
                .unwrap_or_default();
            songs = serde_json::Value::Array(list).to_string();
        }
        data.insert("playlistName".into(), json!(playlist_name));
        data.insert("taskIdForLog".into(), json!(""));
        data.insert("songs".into(), json!(songs));
    }
    request
        .request("/api/playlist/import/name/task/create", data, create_option(&query, ""))
        .await
}
