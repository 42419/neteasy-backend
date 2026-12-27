//! 移植自 NeteaseCloudMusicApi 的 `module/ad_get.js`。
use crate::util::index::{encode_uri_component, obj, Query};
use crate::util::option::create_option_with;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json};

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0 && !f.is_nan()).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn number_or(v: &str, fallback: f64) -> f64 {
    // JS Number(string)
    let t = v.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return fallback,
        "-Infinity" => return fallback,
        _ => {}
    }
    let parsed = if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u128::from_str_radix(hex, 16).map(|n| n as f64).ok()
    } else if let Some(bin) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        u128::from_str_radix(bin, 2).map(|n| n as f64).ok()
    } else if let Some(oct) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        u128::from_str_radix(oct, 8).map(|n| n as f64).ok()
    } else {
        t.parse::<f64>().ok()
    };
    parsed.filter(|n| n.is_finite()).unwrap_or(fallback)
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let type_ids = query.get("type_ids").filter(|s| !s.is_empty()).unwrap_or("[\"400002_0\"]");
    let source = match query.get("source") {
        Some(s) => number_or(s, 167.0),
        None => 167.0,
    };
    let adextjson = query
        .truthy("adextjson")
        .map(str::to_string)
        .unwrap_or_else(|| {
            let src = if source.is_finite() { source } else { 167.0 };
            if src.fract() == 0.0 {
                format!("{{\"source\":{}}}", src as i64)
            } else {
                format!("{{\"source\":{src}}}")
            }
        });
    let uri = format!("/api/ad/get?type_ids={}", encode_uri_component(type_ids));
    let data = obj(json!({ "adextjson": adextjson }));
    let res = request
        .request(&uri, data, create_option_with(&query, "xeapi", "android"))
        .await?;
    let raw = res.body;
    let mut req_id: Value = Value::String(String::new());
    let first_ad = raw.get("ads").and_then(|v| match v {
        Value::Object(m) => m.values().next(),
        Value::Array(a) => a.first(),
        _ => None,
    });
    if let Some(ad) = first_ad {
        {
            if let Some(m) = ad.get("adExtMap") {
                match m {
                    Value::String(s) => {
                        if let Ok(Value::Object(o)) = serde_json::from_str::<Value>(s) {
                            if let Some(v) = o.get("req_id").filter(|v| js_truthy(v)) {
                                req_id = v.clone();
                            }
                        }
                    }
                    Value::Object(o) => {
                        if let Some(v) = o.get("req_id").filter(|v| js_truthy(v)) {
                            req_id = v.clone();
                        }
                    }
                    _ => {}
                }
            }
            if !js_truthy(&req_id) {
                if let Some(v) = ad.get("adLogId").and_then(|v| v.get("requestId")).filter(|v| js_truthy(v)) {
                    req_id = v.clone();
                }
            }
            if !js_truthy(&req_id) {
                if let Some(v) = ad.get("reqId").filter(|v| js_truthy(v)) {
                    req_id = v.clone();
                }
            }
            if !js_truthy(&req_id) {
                if let Some(ext) = ad.get("extJson") {
                    let parsed = match ext {
                        Value::String(s) => serde_json::from_str::<Value>(s).ok(),
                        other => Some(other.clone()),
                    };
                    if let Some(v) = parsed
                        .as_ref()
                        .and_then(|p| p.get("contextInfo"))
                        .and_then(|c| c.get("req_id"))
                        .filter(|v| js_truthy(v))
                    {
                        req_id = v.clone();
                    }
                }
            }
        }
    }
    let ads = raw.get("ads").filter(|v| js_truthy(v)).cloned().unwrap_or(Value::Null);
    let message = raw
        .get("message")
        .filter(|v| js_truthy(v))
        .cloned()
        .unwrap_or(Value::Null);
    Ok(Answer::new(
        200,
        json!({ "code": 200, "ads": ads, "message": message, "extra": { "reqId": req_id } }),
        vec![],
    ))
}
