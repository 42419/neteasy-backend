//! 移植自 NeteaseCloudMusicApi 的 `module/audio_match.js`。
use crate::util::index::{encode_uri_component, Query};
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let duration = query.js("duration");
    let fp = encode_uri_component(&query.js("audioFP"));
    let url = format!(
        "https://interface.music.163.com/api/music/audio/match?sessionId=0123456789abcdef&algorithmCode=shazam_v2&duration={duration}&rawdata={fp}&times=1&decrypt=1"
    );
    let res = request
        .http()
        .get(&url)
        .send()
        .await
        .map_err(|_| Answer::new(500, Value::Null, vec![]))?;
    if !res.status().is_success() {
        return Err(Answer::new(500, Value::Null, vec![]));
    }
    let data: Value = res
        .json()
        .await
        .map_err(|_| Answer::new(500, Value::Null, vec![]))?;
    Ok(Answer::new(
        200,
        json!({ "code": 200, "data": data.get("data").cloned().unwrap_or(Value::Null) }),
        vec![],
    ))
}
