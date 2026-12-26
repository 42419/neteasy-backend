//! `/register/neapikey`：拉取并解码 neapi 密钥配置（对应 `module/register_neapikey.js`）。
use crate::util::config::API_DOMAIN;
use crate::util::index::Query;
use crate::util::request::AnswerResult;
use crate::util::neapi;
use crate::util::request::{Answer, Request};
use serde_json::{json, Map, Value};

const USER_AGENT: &str =
    "NeteaseMusic/9.5.61.260802021928(9005061);Dalvik/2.1.0 (Linux; U; Android 12; HBN-AL00 Build/cd737a2.0)";

fn not_found() -> Answer {
    Answer::new(
        404,
        json!({ "code": 404, "data": null, "msg": "Not Found" }),
        vec![],
    )
}

fn js_number_version(s: Option<&str>) -> String {
    let Some(s) = s else { return "0".into() };
    let t = s.trim();
    if t.is_empty() {
        return "0".into();
    }
    let parsed = if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok().map(|v| v as f64)
    } else {
        t.parse::<f64>().ok()
    };
    match parsed {
        Some(v) if v.is_finite() && v != 0.0 => {
            if v.fract() == 0.0 && v.abs() < 9e15 {
                format!("{}", v as i64)
            } else {
                format!("{v}")
            }
        }
        _ => "0".into(),
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let version = js_number_version(query.get("version"));
    let behavior = if query.get("behavior") == Some("update") {
        "update"
    } else {
        "open"
    };
    let url = format!("{API_DOMAIN}/api/gorilla/algorithm/record");
    let resp = match request
        .http()
        .get(&url)
        .query(&[("version", version.as_str()), ("behavior", behavior)])
        .header("User-Agent", USER_AGENT)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            log::error!("register_neapikey request error: {e}");
            return Err(not_found());
        }
    };
    if !resp.status().is_success() {
        let status = resp.status();
        log::error!("register_neapikey http {status}");
        return Err(not_found());
    }
    let payload: Value = match resp.json().await {
        Ok(v) => v,
        Err(e) => {
            log::error!("register_neapikey json error: {e}");
            return Err(not_found());
        }
    };
    let data = payload.get("data");
    let valid = payload.get("code").and_then(Value::as_i64) == Some(200)
        && data.map(Value::is_object).unwrap_or(false);
    if !valid {
        log::error!("neapi config request failed: {payload}");
        return Err(not_found());
    }
    let data = data.unwrap_or(&Value::Null);
    let file = data
        .get("file")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let circle_time = data.get("circleTime").cloned();
    let config = if let Some(file) = file {
        let raw = match neapi::decode_b64_tolerant(file) {
            Ok(v) => v,
            Err(e) => {
                log::error!("neapi config base64 error: {e}");
                return Err(not_found());
            }
        };
        let cfg = match neapi::decode_config(&raw) {
            Ok(c) => c,
            Err(e) => {
                log::error!("neapi config decode error: {e}");
                return Err(not_found());
            }
        };
        let path = request.data_dir().join("neapi_key");
        Some(neapi::save_neapi_key_to(&path, &cfg, circle_time.clone()))
    } else {
        None
    };

    let mut body = Map::new();
    if let Some(cfg) = &config {
        body.insert("version".into(), json!(cfg.version));
    } else if let Some(v) = data.get("version") {
        body.insert("version".into(), v.clone());
    }
    body.insert("updated".into(), json!(config.is_some()));
    if let Some(ct) = circle_time {
        body.insert("circleTime".into(), ct);
    }
    let mut key_offsets = Map::new();
    if let Some(cfg) = &config {
        let blob = neapi::decode_b64_tolerant(&cfg.key_blob).unwrap_or_default();
        let enc = neapi::decode_b64_tolerant(&cfg.encrypt_key).unwrap_or_default();
        let dec = neapi::decode_b64_tolerant(&cfg.decrypt_key).unwrap_or_default();
        key_offsets.insert(
            "encrypt".into(),
            json!(neapi::key_offsets_blob_index(&blob, &enc)),
        );
        key_offsets.insert(
            "decrypt".into(),
            json!(neapi::key_offsets_blob_index(&blob, &dec)),
        );
    }
    body.insert("keyOffsets".into(), Value::Object(key_offsets));
    Ok(Answer::new(200, Value::Object(body), vec![]))
}
