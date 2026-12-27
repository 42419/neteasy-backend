//! 移植自 NeteaseCloudMusicApi 的 `module/ad_get.js`。
use crate::util::index::{
    encode_uri_component, js_json_number, js_json_parse_value, js_number_value, js_string,
    js_value_truthy, obj, Query,
};
use crate::util::option::create_option_with;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json};

fn build_adextjson(query: &Query, source: f64) -> String {
    if query.raw_body.contains_key("adextjson") {
        let v = &query.raw_body["adextjson"];
        if let Value::String(s) = v {
            return s.clone();
        }
        if js_value_truthy(v) {
            return v.to_string();
        }
    } else if let Some(s) = query.get("adextjson") {
        // query / 表单里的值是字符串，空字符串也按 `typeof === 'string'` 原样使用。
        return s.to_string();
    }
    let src = if source.is_finite() { source } else { 167.0 };
    // 对应 JSON.stringify({ source }): 数字遵循 JS Number#toString 格式（含指数区间与大整数）。
    format!("{{\"source\":{}}}", js_json_number(src))
}

fn js_array_index(key: &str) -> Option<u64> {
    if key.is_empty() || (key.len() > 1 && key.starts_with('0')) {
        return None;
    }
    if !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = key.parse().ok()?;
    if n < 4_294_967_295 {
        Some(n)
    } else {
        None
    }
}

fn source_from_query(query: &Query) -> f64 {
    match query.value("source") {
        Some(v) => js_number_value(&v),
        None => 167.0,
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let type_ids = query
        .truthy_value("type_ids")
        .map(|v| js_string(&v))
        .unwrap_or_else(|| "[\"400002_0\"]".to_string());
    let source = source_from_query(&query);
    let adextjson = build_adextjson(&query, source);
    let uri = format!("/api/ad/get?type_ids={}", encode_uri_component(&type_ids));
    let data = obj(json!({ "adextjson": adextjson }));
    let res = request
        .request(&uri, data, create_option_with(&query, "xeapi", "android"))
        .await?;
    let raw = res.body;
    let mut req_id: Value = Value::String(String::new());
    let first_ad = raw.get("ads").and_then(|v| match v {
        Value::Object(m) => {
            // JS Object.values 的对象键顺序：整数键按数值升序排在最前，其余按插入顺序。
            let mut entries: Vec<(&String, &Value)> = m.iter().collect();
            entries.sort_by(|(a, _), (b, _)| {
                let ai = js_array_index(a);
                let bi = js_array_index(b);
                match (ai, bi) {
                    (Some(x), Some(y)) => x.cmp(&y),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                }
            });
            entries.first().map(|(_, v)| *v)
        }
        Value::Array(a) => a.first(),
        _ => None,
    });
    if let Some(ad) = first_ad {
        {
            if let Some(m) = ad.get("adExtMap") {
                match m {
                    Value::String(s) => {
                        if let Ok(Value::Object(o)) = serde_json::from_str::<Value>(s) {
                            if let Some(v) = o.get("req_id").filter(|v| js_value_truthy(v)) {
                                req_id = v.clone();
                            }
                        }
                    }
                    Value::Object(o) => {
                        if let Some(v) = o.get("req_id").filter(|v| js_value_truthy(v)) {
                            req_id = v.clone();
                        }
                    }
                    _ => {}
                }
            }
            if !js_value_truthy(&req_id) {
                if let Some(v) = ad
                    .get("adLogId")
                    .and_then(|v| v.get("requestId"))
                    .filter(|v| js_value_truthy(v))
                {
                    req_id = v.clone();
                }
            }
            if !js_value_truthy(&req_id) {
                if let Some(v) = ad.get("reqId").filter(|v| js_value_truthy(v)) {
                    req_id = v.clone();
                }
            }
            if !js_value_truthy(&req_id) {
                if let Some(ext) = ad.get("extJson").filter(|v| js_value_truthy(v)) {
                    // 上游走 JSON.parse(ad.extJson)：非字符串先被 ToString（对象会变成
                    // "[object Object]" 并解析失败，跳过该兜底）。
                    if let Some(parsed) = js_json_parse_value(ext) {
                        if let Some(v) = parsed
                            .get("contextInfo")
                            .and_then(|c| c.get("req_id"))
                            .filter(|v| js_value_truthy(v))
                        {
                            req_id = v.clone();
                        }
                    }
                }
            }
        }
    }
    let ads = raw
        .get("ads")
        .filter(|v| js_value_truthy(v))
        .cloned()
        .unwrap_or(Value::Null);
    let message = raw
        .get("message")
        .filter(|v| js_value_truthy(v))
        .cloned()
        .unwrap_or(Value::Null);
    Ok(Answer::new(
        200,
        json!({ "code": 200, "ads": ads, "message": message, "extra": { "reqId": req_id } }),
        vec![],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_uses_js_number_and_adextjson_uses_js_stringify() {
        let q = Query::default();
        assert_eq!(source_from_query(&q), 167.0);
        assert_eq!(build_adextjson(&q, 167.0), "{\"source\":167}");

        for (raw, want_source, want_ext) in [
            (json!(null), 0.0, "{\"source\":0}"),
            (json!(false), 0.0, "{\"source\":0}"),
            (json!(true), 1.0, "{\"source\":1}"),
            (json!("0x10"), 16.0, "{\"source\":16}"),
            (json!([]), 0.0, "{\"source\":0}"),
            (json!([2]), 2.0, "{\"source\":2}"),
        ] {
            let mut q = Query::default();
            q.raw_body.insert("source".into(), raw.clone());
            let source = source_from_query(&q);
            assert_eq!(source, want_source, "source={raw}");
            assert_eq!(build_adextjson(&q, source), want_ext);
        }

        let mut q = Query::default();
        q.raw_body.insert("source".into(), json!("abc"));
        let source = source_from_query(&q);
        assert!(source.is_nan());
        assert_eq!(build_adextjson(&q, source), "{\"source\":167}");

        let q = Query::default();
        assert_eq!(build_adextjson(&q, 0.0), "{\"source\":0}");
        assert_eq!(
            build_adextjson(&q, 1e19),
            "{\"source\":10000000000000000000}"
        );
        assert_eq!(build_adextjson(&q, 1e21), "{\"source\":1e+21}");
        assert_eq!(build_adextjson(&q, 1e-7), "{\"source\":1e-7}");
    }

    #[test]
    fn adextjson_keeps_string_and_serializes_truthy_native_values() {
        let mut q = Query::default();
        q.raw_body.insert("adextjson".into(), json!(""));
        assert_eq!(build_adextjson(&q, 0.0), "");

        let mut q = Query::default();
        q.raw_body.insert("adextjson".into(), json!({"k": [1, 2]}));
        assert_eq!(build_adextjson(&q, 0.0), "{\"k\":[1,2]}");

        let mut q = Query::default();
        q.raw_body.insert("adextjson".into(), json!(false));
        assert_eq!(build_adextjson(&q, 3.0), "{\"source\":3}");

        let mut q = Query::default();
        q.params.insert("adextjson".into(), "".into());
        assert_eq!(build_adextjson(&q, 0.0), "");
    }

    #[test]
    fn object_values_order_puts_array_indices_first() {
        assert_eq!(js_array_index("0"), Some(0));
        assert_eq!(js_array_index("10"), Some(10));
        assert_eq!(js_array_index("01"), None);
        assert_eq!(js_array_index("-1"), None);
        assert_eq!(js_array_index("a"), None);
    }
}
