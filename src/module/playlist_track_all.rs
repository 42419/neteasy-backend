//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_track_all.js`。
use crate::util::index::{js_parse_int, js_string, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{json, Value};

/// 对应 JS 的 `parseInt(query.key) || default`（先按 `String(value)` 做转换）。
fn parse_int_default(query: &Query, key: &str, default: i64) -> i64 {
    let parsed = query
        .value(key)
        .and_then(|v| js_parse_int(&js_string(&v)));
    match parsed {
        Some(n) if n != 0.0 && n.is_finite() => {
            if n >= i64::MAX as f64 {
                i64::MAX
            } else if n <= i64::MIN as f64 {
                i64::MIN
            } else {
                n as i64
            }
        }
        _ => default,
    }
}

/// JS `Array.prototype.slice(start, end)` 对下标的归一化与裁剪。
fn js_slice_range(len: usize, start: i64, end: i64) -> (usize, usize) {
    let len_i = len as i64;
    let norm = |x: i64| -> usize {
        let y = if x < 0 { len_i.saturating_add(x) } else { x };
        y.clamp(0, len_i) as usize
    };
    let left = norm(start);
    let right = norm(end);
    if right > left {
        (left, right)
    } else {
        (left, left)
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "n": 100000,
        "s": query.or("s", json!(8)),
    }));
    let limit = parse_int_default(&query, "limit", 1000);
    let offset = parse_int_default(&query, "offset", 0);
    let res = request.request("/api/v6/playlist/detail", data, create_option(&query, "")).await?;
    // 歌单不存在时上游会抛 TypeError（没有 body，对外表现为 404）
    let track_ids = res
        .body
        .pointer("/playlist/trackIds")
        .and_then(Value::as_array)
        .ok_or_else(|| Answer::new(500, Value::Null, vec![]))?;
    let (start, end) = js_slice_range(track_ids.len(), offset, offset.saturating_add(limit));
    let c = format!(
        "[{}]",
        track_ids[start..end]
            .iter()
            .map(|t| format!(
                "{{\"id\":{}}}",
                t.get("id").map(js_string).unwrap_or_else(|| "undefined".into())
            ))
            .collect::<Vec<_>>()
            .join(",")
    );
    request.request("/api/v3/song/detail", obj(json!({ "c": c })), create_option(&query, "")).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_int_and_slice_match_js() {
        let mut q = Query::default();
        q.raw_body.insert("limit".into(), json!(1.9));
        q.raw_body.insert("offset".into(), json!([2]));
        assert_eq!(parse_int_default(&q, "limit", 1000), 1);
        assert_eq!(parse_int_default(&q, "offset", 0), 2);
        q.raw_body.insert("limit".into(), json!("10abc"));
        assert_eq!(parse_int_default(&q, "limit", 1000), 10);
        q.raw_body.insert("limit".into(), json!(0));
        assert_eq!(parse_int_default(&q, "limit", 1000), 1000);
        assert_eq!(js_slice_range(5, 0, -2), (0, 3));
        assert_eq!(js_slice_range(5, -2, 99), (3, 5));
        assert_eq!(js_slice_range(5, 4, 2), (4, 4));
    }
}
