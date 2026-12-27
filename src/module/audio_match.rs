//! 移植自 NeteaseCloudMusicApi 的 `module/audio_match.js`。
use crate::util::index::{encode_uri_component, Query};
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let duration = query.js("duration");
    let fp = encode_uri_component(&query.js("audioFP"));
    let url = format!(
        "https://interface.music.163.com/api/music/audio/match?sessionId=0123456789abcdef&algorithmCode=shazam_v2&duration={duration}&rawdata={fp}&times=1&decrypt=1"
    );
    let res = request
        .http()
        .get(&url)
        .header("Accept", "application/json, text/plain, */*")
        .send()
        .await
        .map_err(|_| Answer::new(500, Value::Null, vec![]))?;
    if !res.status().is_success() {
        return Err(Answer::new(500, Value::Null, vec![]));
    }
    let bytes = res
        .bytes()
        .await
        .map_err(|_| Answer::new(500, Value::Null, vec![]))?;
    // Axios 默认 transformResponse：能 JSON.parse 就解析，失败保留原文字符串
    let mut data = serde_json::from_slice::<Value>(&bytes).unwrap_or_else(|_| {
        Value::String(String::from_utf8_lossy(&bytes).into_owned())
    });
    crate::util::index::js_normalize_json(&mut data);
    if data.is_null() {
        // JS 里 res.data.data 访问 null 属性会抛 TypeError → 404
        return Err(Answer::new(500, Value::Null, vec![]));
    }
    let mut body = Map::new();
    body.insert("code".into(), json!(200));
    if let Some(v) = data.get("data") {
        body.insert("data".into(), v.clone());
    }
    Ok(Answer::new(200, Value::Object(body), vec![]))
}
