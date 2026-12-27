//! 移植自 NeteaseCloudMusicApi 的 `module/ad_listening_rights_gain.js`。
use crate::util::index::{js_parse_int, obj, Data, Query};
use crate::util::option::create_option_with;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};

fn safe_parse(s: &str) -> Option<Value> {
    serde_json::from_str::<Value>(s).ok()
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn parse_int_value(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().filter(|f| f.is_finite()).map(|f| f.trunc() as i64)),
        Value::String(s) => js_parse_int(s),
        _ => None,
    }
}

/// `query.name ? parseInt(query.name) : ...` 中 parseInt 的 JSON 结果：
/// NaN 在 JSON.stringify 里变成 null，且不会回退到 hint。
fn parse_query_int(query: &Query, name: &str) -> Option<Value> {
    query.truthy(name).map(|s| {
        js_parse_int(s)
            .map(|n| json!(n))
            .unwrap_or(Value::Null)
    })
}

/// `query.name ? parseInt(query.name) : hint.name !== undefined ? parseInt(hint.name) : undefined`
fn parse_query_or_hint(query: &Query, hint: &Map<String, Value>, name: &str) -> Option<Value> {
    if let Some(v) = parse_query_int(query, name) {
        return Some(v);
    }
    hint.get(name).map(|v| {
        parse_int_value(v)
            .map(|n| json!(n))
            .unwrap_or(Value::Null)
    })
}

fn stringify_js(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let time = crate::util::index::now_ms() as i64;
    let mut req_uid: Value = query.or("reqUid", Value::String(String::new()));
    // 上游直接读取 query.xxx：JSON body 的原生类型（对象/数组/数字/null）必须保留
    let mut context_info: Option<Value> = query.value("contextInfo");
    let mut creative_type: Option<Value> = query.value("creativeType");
    let mut general_rights_info: Option<Value> = query.value("generalRightsInfo");
    let mut hint: Map<String, Value> = Map::new();

    let need_ad = !truthy(&req_uid) || context_info.is_none() || creative_type.is_none();
    if need_ad {
        let mut ad_query = query.clone();
        let type_ids = query
            .truthy("type_ids")
            .unwrap_or("[\"400002_0\"]")
            .to_string();
        ad_query.params.insert("type_ids".into(), type_ids);
        if let Ok(ad_res) = crate::module::ad_get::handle(ad_query, request).await {
            // Object.values(ads || {})[0]
            let ads_first = match ad_res.body.get("ads") {
                Some(Value::Object(m)) => m.values().next().cloned(),
                Some(Value::Array(a)) => a.first().cloned(),
                _ => None,
            };
            if let Some(ad) = ads_first.filter(truthy) {
                let ext = ad.get("extJson").and_then(|v| match v {
                    Value::String(s) => safe_parse(s),
                    other => Some(other.clone()),
                });
                let ext_map = ad.get("adExtMap").and_then(|v| match v {
                    Value::String(s) => safe_parse(s),
                    other => Some(other.clone()),
                });
                if !truthy(&req_uid) {
                    let pick = |v: Option<&Value>| v.filter(|x| truthy(x)).cloned();
                    req_uid = pick(
                        ext.as_ref().and_then(|v| v.pointer("/contextInfo/req_id")),
                    )
                    .or_else(|| pick(ext_map.as_ref().and_then(|v| v.get("req_id"))))
                    .or_else(|| pick(ad.pointer("/adLogId/requestId")))
                    .or_else(|| pick(ad.get("reqId")))
                    .or_else(|| pick(ad_res.body.pointer("/extra/reqId")))
                    .unwrap_or_else(|| Value::String(String::new()));
                }
                if context_info.is_none() {
                    let pick = |v: Option<&Value>| v.filter(|x| truthy(x)).cloned();
                    let ci = pick(
                        ext.as_ref()
                            .and_then(|v| v.get("contextInfo")),
                    )
                    .or_else(|| pick(ad.pointer("/adLogId/contextInfo")))
                    .or_else(|| pick(ad.get("showContext")));
                    if let Some(ci) = ci {
                        let ci = if ci.is_string() {
                            ci
                        } else {
                            Value::String(stringify_js(&ci))
                        };
                        context_info = Some(ci);
                    }
                }
                if creative_type.is_none() {
                    if let Some(ct) = ad.get("creativeType") {
                        // 注意：null 也满足 ad?.creativeType !== undefined
                        creative_type = Some(ct.clone());
                    }
                }
                if general_rights_info.is_none() {
                    if let Some(g) = ad.get("generalRightsInfo").filter(|v| truthy(v)) {
                        let g = if g.is_string() {
                            g.clone()
                        } else {
                            Value::String(stringify_js(g))
                        };
                        general_rights_info = Some(g);
                    }
                }
                let hint_cfg = ad.get("listeningRightHintInfo").and_then(|v| match v {
                    Value::String(s) => safe_parse(s),
                    other if truthy(other) => Some(other.clone()),
                    _ => None,
                });
                let gri = ad.get("generalRightsInfo").and_then(|v| match v {
                    Value::String(s) => safe_parse(s),
                    other if truthy(other) => Some(other.clone()),
                    _ => None,
                });
                if let Some(Value::Object(m)) = hint_cfg {
                    for (k, v) in m {
                        hint.insert(k, v);
                    }
                }
                if let Some(Value::Object(m)) = gri {
                    for (k, v) in m {
                        hint.insert(k, v);
                    }
                }
            }
        }
    }

    // rightsGainMethod: query truthy ? parseInt(query) : hint.rightsGainMethod || 2
    // 注意上游对 hint 的值不做 parseInt，原生类型/字符串直接透传
    let rights_gain_method = if let Some(v) = parse_query_int(&query, "rightsGainMethod") {
        v
    } else if let Some(h) = hint.get("rightsGainMethod").filter(|v| truthy(v)) {
        h.clone()
    } else {
        json!(2)
    };
    let method_num = rights_gain_method.as_f64();

    let exposure_time = parse_query_int(&query, "exposureTime").unwrap_or_else(|| json!(time));
    let click_time = parse_query_int(&query, "clickTime").unwrap_or_else(|| json!(time));
    let user_id = parse_query_int(&query, "uid");
    let extra_rights_type = parse_query_or_hint(&query, &hint, "extraRightsType");
    let play_continuously = query.truthy("playContinuously").is_some();
    let source = parse_query_or_hint(&query, &hint, "source");
    let creative = match &creative_type {
        None => json!(36),
        Some(v) => parse_int_value(v)
            .map(|n| json!(n))
            .unwrap_or(Value::Null),
    };
    let extra_method = parse_query_or_hint(&query, &hint, "extraRightsGainMethod");
    let extra_duration = parse_query_or_hint(&query, &hint, "extraRightsGainDuration");
    let next_duration = parse_query_or_hint(&query, &hint, "nextRightsGainDuration");
    let rights_type = parse_query_or_hint(&query, &hint, "rightsGainType");
    let rights_duration = parse_query_or_hint(&query, &hint, "rightsGainDuration");
    let step = parse_query_int(&query, "gainMethodStep");
    // query.rightsExtJson || hint.rightsExtJson || undefined：保留 JSON 原生对象/数组
    let rights_ext: Option<Value> = {
        let fallback = hint
            .get("rightsExtJson")
            .filter(|v| truthy(v))
            .cloned()
            .unwrap_or(Value::Null);
        let v = query.or("rightsExtJson", fallback);
        (!v.is_null()).then_some(v)
    };
    // query.appInfo ? JSON.parse(query.appInfo) : undefined；解析失败时上游抛错 → 404
    let app_info: Option<Value> = if let Some(s) = query.truthy("appInfo") {
        match serde_json::from_str::<Value>(s) {
            Ok(v) => Some(v),
            Err(_) => return Err(Answer::new(404, Value::Null, vec![])),
        }
    } else {
        None
    };
    let installed = parse_query_int(&query, "installed");
    let sniff_time = if method_num == Some(3.0) || method_num == Some(6.0) {
        Some(parse_query_int(&query, "sniffTime").unwrap_or_else(|| json!(time)))
    } else {
        None
    };

    // 严格按照上游对象字面量的键顺序输出（NaN 已转为 null）
    let mut ordered: Map<String, Value> = Map::new();
    ordered.insert("reqUid".into(), req_uid);
    ordered.insert("exposureTime".into(), exposure_time);
    if let Some(v) = user_id {
        ordered.insert("userId".into(), v);
    }
    ordered.insert("clickTime".into(), click_time);
    if let Some(v) = extra_rights_type {
        ordered.insert("extraRightsType".into(), v);
    }
    ordered.insert("playContinuously".into(), json!(play_continuously));
    if let Some(v) = source {
        ordered.insert("source".into(), v);
    }
    ordered.insert("creativeType".into(), creative);
    ordered.insert("rightsGainMethod".into(), rights_gain_method);
    if let Some(v) = extra_method {
        ordered.insert("extraRightsGainMethod".into(), v);
    }
    if let Some(v) = extra_duration {
        ordered.insert("extraRightsGainDuration".into(), v);
    }
    if let Some(v) = next_duration {
        ordered.insert("nextRightsGainDuration".into(), v);
    }
    if let Some(v) = rights_type {
        ordered.insert("rightsGainType".into(), v);
    }
    if let Some(v) = rights_duration {
        ordered.insert("rightsGainDuration".into(), v);
    }
    if let Some(v) = step {
        ordered.insert("gainMethodStep".into(), v);
    }
    if let Some(v) = general_rights_info {
        ordered.insert("generalRightsInfo".into(), v);
    }
    if let Some(v) = rights_ext {
        ordered.insert("rightsExtJson".into(), v);
    }
    if let Some(v) = app_info {
        ordered.insert("appInfo".into(), v);
    }
    if let Some(v) = context_info {
        ordered.insert("contextInfo".into(), v);
    }
    if let Some(v) = installed {
        ordered.insert("installed".into(), v);
    }
    if let Some(v) = sniff_time {
        ordered.insert("sniffTime".into(), v);
    }
    let req_param = serde_json::to_string(&Value::Object(ordered)).unwrap_or_default();
    let data: Data = obj(json!({ "reqParam": req_param }));
    let res = request
        .request(
            "/api/ad/listening/rights/gain",
            data,
            create_option_with(&query, "xeapi", "android"),
        )
        .await?;
    Ok(Answer::new(200, json!({ "code": 200, "data": res.body }), vec![]))
}
