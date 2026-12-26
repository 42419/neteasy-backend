//! 移植自 NeteaseCloudMusicApi 的 `module/ad_listening_rights_gain.js`。
use crate::util::index::{js_parse_int, obj, Data, Query};
use crate::util::option::create_option_with;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn safe_parse(s: &str) -> Option<Value> {
    serde_json::from_str::<Value>(s).ok()
}

fn as_string(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

fn parse_i64_val(v: &str) -> Option<i64> {
    js_parse_int(v)
}

fn parse_i64_value(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f.trunc() as i64)),
        Value::String(s) => js_parse_int(s),
        _ => None,
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let time = crate::util::index::now_ms() as i64;
    let mut req_uid = query.get("reqUid").unwrap_or("").to_string();
    let mut context_info: Option<String> = query.get("contextInfo").map(str::to_string);
    let mut creative_type: Option<String> = query.get("creativeType").map(str::to_string);
    let mut general_rights_info: Option<String> = query.get("generalRightsInfo").map(str::to_string);
    let mut hint: HashMap<String, Value> = HashMap::new();

    let need_ad = req_uid.is_empty() || context_info.is_none() || creative_type.is_none();
    if need_ad {
        let mut ad_query = query.clone();
        let type_ids = query
            .get("type_ids")
            .filter(|s| !s.is_empty())
            .unwrap_or("[\"400002_0\"]")
            .to_string();
        ad_query.params.insert("type_ids".into(), type_ids);
        if let Ok(ad_res) = crate::module::ad_get::handle(ad_query, request).await {
            if let Some(ad) = ad_res.body.get("ads").and_then(Value::as_object).and_then(|m| m.values().next()) {
                if req_uid.is_empty() {
                    let ext = ad.get("extJson").and_then(|v| match v {
                        Value::String(s) => safe_parse(s),
                        other => Some(other.clone()),
                    });
                    let ext_map = ad.get("adExtMap").and_then(|v| match v {
                        Value::String(s) => safe_parse(s),
                        other => Some(other.clone()),
                    });
                    req_uid = ext
                        .as_ref()
                        .and_then(|v| v.pointer("/contextInfo/req_id"))
                        .and_then(|v| as_string(Some(v)))
                        .or_else(|| ext_map.as_ref().and_then(|v| v.get("req_id")).and_then(|v| as_string(Some(v))))
                        .or_else(|| ad.pointer("/adLogId/requestId").and_then(|v| as_string(Some(v))))
                        .or_else(|| ad.get("reqId").and_then(|v| as_string(Some(v))))
                        .or_else(|| ad_res.body.pointer("/extra/reqId").and_then(|v| as_string(Some(v))))
                        .unwrap_or_default();
                }
                if context_info.is_none() {
                    let ci = ad
                        .pointer("/extJson")
                        .and_then(|v| match v {
                            Value::String(s) => safe_parse(s),
                            other => Some(other.clone()),
                        })
                        .and_then(|ext| ext.get("contextInfo").cloned())
                        .or_else(|| ad.pointer("/adLogId/contextInfo").cloned())
                        .or_else(|| ad.get("showContext").cloned());
                    if let Some(ci) = ci.filter(|v| !v.is_null()) {
                        context_info = Some(match ci {
                            Value::String(s) => s,
                            other => other.to_string(),
                        });
                    }
                }
                if creative_type.is_none() {
                    if let Some(ct) = ad.get("creativeType") {
                        if !ct.is_null() {
                            creative_type = as_string(Some(ct));
                        }
                    }
                }
                if general_rights_info.is_none() {
                    if let Some(g) = ad.get("generalRightsInfo") {
                        if !g.is_null() {
                            general_rights_info = Some(match g {
                                Value::String(s) => s.clone(),
                                other => other.to_string(),
                            });
                        }
                    }
                }
                let hint_cfg = ad.get("listeningRightHintInfo").and_then(|v| match v {
                    Value::String(s) => safe_parse(s),
                    other => Some(other.clone()),
                });
                let gri = ad.get("generalRightsInfo").and_then(|v| match v {
                    Value::String(s) => safe_parse(s),
                    other => Some(other.clone()),
                });
                if let Some(Value::Object(m)) = hint_cfg {
                    for (k, v) in m { hint.insert(k, v); }
                }
                if let Some(Value::Object(m)) = gri {
                    for (k, v) in m { hint.insert(k, v); }
                }
            }
        }
    }

    let rights_gain_method = query
        .truthy("rightsGainMethod")
        .and_then(parse_i64_val)
        .or_else(|| parse_i64_value(hint.get("rightsGainMethod")))
        .unwrap_or(2);
    let parse_query_or_hint = |name: &str| -> Option<i64> {
        query
            .truthy(name)
            .and_then(parse_i64_val)
            .or_else(|| parse_i64_value(hint.get(name)))
    };
    let exposure_time = query
        .truthy("exposureTime")
        .and_then(parse_i64_val)
        .unwrap_or(time);
    let click_time = query
        .truthy("clickTime")
        .and_then(parse_i64_val)
        .unwrap_or(time);
    let user_id = query.truthy("uid").and_then(parse_i64_val);
    let extra_rights_type = parse_query_or_hint("extraRightsType");
    let play_continuously = query.truthy("playContinuously").is_some();
    let source = parse_query_or_hint("source");
    let creative = creative_type
        .as_deref()
        .and_then(parse_i64_val)
        .unwrap_or(36);
    let extra_method = parse_query_or_hint("extraRightsGainMethod");
    let extra_duration = parse_query_or_hint("extraRightsGainDuration");
    let next_duration = parse_query_or_hint("nextRightsGainDuration");
    let rights_type = parse_query_or_hint("rightsGainType");
    let rights_duration = parse_query_or_hint("rightsGainDuration");
    let step = query.truthy("gainMethodStep").and_then(parse_i64_val);
    let rights_ext = query
        .get("rightsExtJson")
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| hint.get("rightsExtJson").and_then(|v| as_string(Some(v))));
    let app_info: Option<Value> = query.get("appInfo").and_then(|s| serde_json::from_str::<Value>(s).ok());
    let installed = query.truthy("installed").and_then(parse_i64_val);
    let sniff_time = if rights_gain_method == 3 || rights_gain_method == 6 {
        Some(query.truthy("sniffTime").and_then(parse_i64_val).unwrap_or(time))
    } else {
        None
    };

    let mut param = Map::new();
    let mut put = |k: &str, v: Value| { param.insert(k.to_string(), v); };
    put("reqUid", json!(req_uid));
    put("exposureTime", json!(exposure_time));
    if let Some(v) = user_id { put("userId", json!(v)); }
    put("clickTime", json!(click_time));
    if let Some(v) = extra_rights_type { put("extraRightsType", json!(v)); }
    put("playContinuously", json!(play_continuously));
    if let Some(v) = source { put("source", json!(v)); }
    put("creativeType", json!(creative));
    put("rightsGainMethod", json!(rights_gain_method));
    if let Some(v) = extra_method { put("extraRightsGainMethod", json!(v)); }
    if let Some(v) = extra_duration { put("extraRightsGainDuration", json!(v)); }
    if let Some(v) = next_duration { put("nextRightsGainDuration", json!(v)); }
    if let Some(v) = rights_type { put("rightsGainType", json!(v)); }
    if let Some(v) = rights_duration { put("rightsGainDuration", json!(v)); }
    if let Some(v) = step { put("gainMethodStep", json!(v)); }
    let mut rights_param: Map<String, Value> = Map::new();
    if let Some(v) = general_rights_info {
        rights_param.insert("generalRightsInfo".into(), Value::String(v));
    }
    if let Some(v) = rights_ext { rights_param.insert("rightsExtJson".into(), Value::String(v)); }
    if let Some(v) = app_info { rights_param.insert("appInfo".into(), v); }
    if let Some(v) = context_info { rights_param.insert("contextInfo".into(), Value::String(v)); }
    if let Some(v) = installed { rights_param.insert("installed".into(), json!(v)); }
    if let Some(v) = sniff_time { rights_param.insert("sniffTime".into(), json!(v)); }
    // 合并两段字段（保持上游字段顺序的近似）
    let mut ordered = Map::new();
    for key in [
        "reqUid","exposureTime","userId","clickTime","extraRightsType","playContinuously","source",
        "creativeType","rightsGainMethod","extraRightsGainMethod","extraRightsGainDuration",
        "nextRightsGainDuration","rightsGainType","rightsGainDuration","gainMethodStep",
        "generalRightsInfo","rightsExtJson","appInfo","contextInfo","installed","sniffTime",
    ] {
        if let Some(v) = param.get(key).or_else(|| rights_param.get(key)) {
            ordered.insert(key.to_string(), v.clone());
        }
    }
    let req_param = serde_json::to_string(&Value::Object(ordered)).unwrap_or_default();
    let data: Data = obj(json!({ "reqParam": req_param }));
    let res = request
        .request("/api/ad/listening/rights/gain", data, create_option_with(&query, "xeapi", "android"))
        .await?;
    Ok(Answer::new(200, json!({ "code": 200, "data": res.body }), vec![]))
}
