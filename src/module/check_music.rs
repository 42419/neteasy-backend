//! 移植自 NeteaseCloudMusicApi 的 `module/check_music.js`。
use crate::util::index::{js_parse_int, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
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
    let loose_eq_200 = |v: &Value| -> bool {
        match v {
            Value::Number(n) => n.as_f64() == Some(200.0),
            Value::String(s) => {
                let t = s.trim();
                if t.is_empty() {
                    false
                } else {
                    let parsed = if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                        u128::from_str_radix(hex, 16).map(|n| n as f64).ok()
                    } else {
                        t.parse::<f64>().ok()
                    };
                    parsed == Some(200.0)
                }
            }
            _ => false,
        }
    };
    let body_ok = res.body.get("code").is_some_and(loose_eq_200);
    let playable = if body_ok {
        // response.body.data[0].code：data/data[0] 缺失或为 null 时 JS 抛 TypeError → 404
        let first = res
            .body
            .get("data")
            .and_then(Value::as_array)
            .and_then(|a| a.first());
        match first {
            None | Some(Value::Null) => return Err(Answer::new(500, Value::Null, vec![])),
            Some(v) => v.get("code").is_some_and(loose_eq_200),
        }
    } else {
        false
    };
    res.body = if playable {
        json!({ "code": 200, "success": true, "message": "ok" })
    } else {
        json!({ "code": 200, "success": false, "message": "亲爱的,暂无版权" })
    };
    Ok(res)
}
