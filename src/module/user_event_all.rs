//! 移植自 NeteaseCloudMusicApi 的 `module/user_event_all.js`。
use crate::util::index::{js_string, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json, Map};
use std::collections::HashSet;

const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 1000;

fn is_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|f| f != 0.0).unwrap_or(false),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn value_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        other => js_string(other),
    }
}

fn numeric_value(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() { Some(0.0) } else { t.parse::<f64>().ok().filter(|f| f.is_finite()) }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let account = crate::module::user_account::handle(query.clone(), request).await?;
    let uid = account
        .body
        .pointer("/account/id")
        .filter(|v| is_truthy(Some(v)))
        .or_else(|| account.body.pointer("/profile/userId").filter(|v| is_truthy(Some(v))))
        .cloned();
    let Some(uid) = uid else {
        let code = account.body.get("code");
        let bad_code = is_truthy(code) && code.and_then(Value::as_i64) != Some(200);
        if account.status != 200 || bad_code {
            return Ok(account);
        }
        return Ok(Answer::new(
            401,
            json!({ "code": 401, "message": "A valid login cookie is required" }),
            account.cookie,
        ));
    };

    let mut cookies = account.cookie;
    let mut events: Vec<Value> = Vec::new();
    let mut event_ids: HashSet<String> = HashSet::new();
    let mut cursors: HashSet<String> = HashSet::new();
    let mut lasttime: Value = json!(-1);
    let mut more = true;
    let mut page_count = 0usize;
    let mut size: Option<f64> = None;

    while more {
        page_count += 1;
        let data = obj(json!({
            "getcounts": true,
            "time": lasttime.clone(),
            "limit": PAGE_SIZE,
            "total": false,
            "fromRN": "true",
        }));
        let page = request
            .request(
                &format!("/api/event/get/{}", value_string(&uid)),
                data,
                create_option(&query, ""),
            )
            .await?;
        cookies.extend(page.cookie.iter().cloned());
        if page.status != 200 || page.body.get("code").and_then(Value::as_i64) != Some(200) {
            return Ok(Answer::new(page.status, page.body, cookies));
        }
        if page_count == 1 {
            let reported = page.body.get("size");
            let numeric = match reported {
                None | Some(Value::Null) => None,
                Some(Value::Number(n)) => n.as_f64().filter(|f| f.is_finite()),
                Some(Value::String(s)) => numeric_value(s),
                Some(Value::Bool(b)) => Some(if *b { 1.0 } else { 0.0 }),
                _ => None,
            };
            size = numeric;
        }
        if let Some(Value::Array(arr)) = page.body.get("events") {
            for event in arr {
                if event.get("id").map(|v| !v.is_null()).unwrap_or(false) {
                    let id = value_string(&event["id"]);
                    if event_ids.insert(id) {
                        events.push(event.clone());
                    }
                } else {
                    events.push(event.clone());
                }
            }
        }
        more = is_truthy(page.body.get("more"));
        lasttime = page.body.get("lasttime").cloned().unwrap_or(Value::Null);
        if more {
            let cursor = if lasttime.is_null() { String::new() } else { value_string(&lasttime) };
            if cursor.is_empty() || cursors.contains(&cursor) {
                return Ok(Answer::new(
                    502,
                    json!({ "code": 502, "message": "Upstream event pagination cursor stalled" }),
                    cookies,
                ));
            }
            cursors.insert(cursor);
        }
        if more && page_count >= MAX_PAGES {
            return Ok(Answer::new(
                502,
                json!({ "code": 502, "message": format!("Upstream event pagination exceeded {MAX_PAGES} pages") }),
                cookies,
            ));
        }
    }

    let retrieved_count = events.len() as f64;
    let size_value = size.map(|n| if n.fract() == 0.0 { json!(n as i64) } else { json!(n) });
    let unavailable = size.map(|s| {
        let v = (s - retrieved_count).max(0.0);
        if v.fract() == 0.0 { json!(v as i64) } else { json!(v) }
    });
    let size_mismatch = size.map(|s| json!(s != retrieved_count));
    let lasttime_out = if lasttime.is_null() { Value::Null } else { lasttime };
    let mut body = Map::new();
    body.insert("code".into(), json!(200));
    body.insert("events".into(), Value::Array(events));
    body.insert("size".into(), size_value.unwrap_or(Value::Null));
    body.insert("retrievedCount".into(), json!(retrieved_count as usize));
    body.insert("unavailableCount".into(), unavailable.unwrap_or(Value::Null));
    body.insert("sizeMismatch".into(), size_mismatch.unwrap_or(Value::Null));
    body.insert("pageCount".into(), json!(page_count));
    body.insert("more".into(), json!(false));
    body.insert("lasttime".into(), lasttime_out);
    Ok(Answer::new(200, Value::Object(body), cookies))
}
