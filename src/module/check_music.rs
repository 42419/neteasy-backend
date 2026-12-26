//! 移植自 NeteaseCloudMusicApi 的 `module/check_music.js`。
use crate::util::index::{js_parse_int, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let id = js_parse_int(query.get("id").unwrap_or(""))
        .map(|n| n.to_string())
        .unwrap_or_else(|| "NaN".to_string());
    let br = js_parse_int(query.truthy("br").unwrap_or("999000"))
        .map(Value::from)
        .unwrap_or(Value::Null);
    let _ = obj;
    let mut data = serde_json::Map::new();
    data.insert("ids".into(), Value::String(format!("[{id}]")));
    data.insert("br".into(), br);
    let mut res = request
        .request("/api/song/enhance/player/url", data, create_option(&query, "weapi"))
        .await?;
    let playable = res.body.get("code").and_then(Value::as_i64) == Some(200)
        && res
            .body
            .get("data")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(|v| v.get("code"))
            .and_then(Value::as_i64)
            == Some(200);
    res.body = if playable {
        json!({ "code": 200, "success": true, "message": "ok" })
    } else {
        json!({ "code": 200, "success": false, "message": "亲爱的,暂无版权" })
    };
    Ok(res)
}
