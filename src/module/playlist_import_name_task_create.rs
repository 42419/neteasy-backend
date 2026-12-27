//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_import_name_task_create.js`。
//! 歌单导入-元数据/文字/链接导入。
use crate::util::index::{js_string, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

/// 对应 JS 的 `new Date().toLocaleString()` 默认格式（Node 默认 en-US / zh-CN 环境）。
fn format_locale_datetime(tm: &libc::tm, zh: bool) -> String {
    let year = tm.tm_year + 1900;
    let month = tm.tm_mon + 1;
    let day = tm.tm_mday;
    if zh {
        format!(
            "{year}/{month}/{day} {:02}:{:02}:{:02}",
            tm.tm_hour, tm.tm_min, tm.tm_sec
        )
    } else {
        let hour12 = match tm.tm_hour % 12 {
            0 => 12,
            h => h,
        };
        let ampm = if tm.tm_hour < 12 { "AM" } else { "PM" };
        format!(
            "{month}/{day}/{year}, {hour12}:{:02}:{:02} {ampm}",
            tm.tm_min, tm.tm_sec
        )
    }
}

fn local_time(secs: libc::time_t) -> libc::tm {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    #[cfg(unix)]
    unsafe {
        // SAFETY: `secs` 与输出 `tm` 都是有效的栈上指针，localtime_r 只写入 `tm`。
        libc::localtime_r(&secs, &mut tm);
    }
    #[cfg(windows)]
    unsafe {
        // SAFETY: Windows 的 localtime_s 参数顺序是 (输出 tm, 输入时间戳)。
        libc::localtime_s(&mut tm, &secs);
    }
    tm
}

fn default_playlist_name() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    let tm = local_time(secs);
    let locale = std::env::var("LC_ALL")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var("LC_TIME").ok().filter(|v| !v.is_empty()))
        .or_else(|| std::env::var("LANG").ok().filter(|v| !v.is_empty()))
        .unwrap_or_default()
        .to_ascii_lowercase();
    format!(
        "导入音乐 {}",
        format_locale_datetime(&tm, locale.starts_with("zh"))
    )
}

/// 对应 JS 的 `encodeURI`：保留 URI 保留字符，其余按 UTF-8 百分号编码。
fn encode_uri(s: &str) -> String {
    use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
    const SET: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b';').remove(b',').remove(b'/').remove(b'?').remove(b':').remove(b'@')
        .remove(b'&').remove(b'=').remove(b'+').remove(b'$').remove(b'-').remove(b'_')
        .remove(b'.').remove(b'!').remove(b'~').remove(b'*').remove(b'\'').remove(b'(')
        .remove(b')').remove(b'#');
    utf8_percent_encode(s, SET).to_string()
}
fn upstream_reject() -> crate::util::request::Answer {
    // 上游 JSON.parse 抛 SyntaxError / 非数组调用 .map 抛 TypeError，均无 body → 404
    crate::util::request::Answer::new(404, Value::Null, vec![])
}

fn parse_json_array(raw: &str) -> Result<Vec<Value>, crate::util::request::Answer> {
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Array(items)) => Ok(items),
        _ => Err(upstream_reject()),
    }
}

fn build(query: &Query) -> Result<serde_json::Map<String, Value>, crate::util::request::Answer> {
    let mut data = obj(json!({ "importStarPlaylist": query.or("importStarPlaylist", json!(false)) }));
    if let Some(local) = query.truthy_value("local") {
        // 上游是 `JSON.parse(query.local)`：原生数组/对象先按 String(value) 转换。
        let arr = parse_json_array(&js_string(&local))?;
        let mut songs = Vec::with_capacity(arr.len());
        for e in arr {
            if e.is_null() {
                // `e.name` 对 null 抛 TypeError
                return Err(upstream_reject());
            }
            let mut m = serde_json::Map::new();
            if let Some(v) = e.get("name") { m.insert("songName".into(), v.clone()); }
            if let Some(v) = e.get("artist") { m.insert("artistName".into(), v.clone()); }
            if let Some(v) = e.get("album") { m.insert("albumName".into(), v.clone()); }
            songs.push(Value::Object(m));
        }
        data.insert("multiSongs".into(), json!(Value::Array(songs).to_string()));
    } else {
        let playlist_name = query
            .truthy_value("playlistName")
            .unwrap_or_else(|| json!(default_playlist_name()));
        let mut songs = String::new();
        if let Some(text) = query.truthy_value("text") {
            let text = js_string(&text);
            let url = encode_uri(&format!("rpc://playlist/import?text={text}"));
            songs = json!([{ "name": playlist_name.clone(), "type": "", "url": url }]).to_string();
        }
        if let Some(link) = query.truthy_value("link") {
            let arr = parse_json_array(&js_string(&link))?;
            let list: Vec<Value> = arr
                .iter()
                .map(|e| {
                    let url = encode_uri(&js_string(e));
                    json!({ "name": playlist_name.clone(), "type": "", "url": url })
                })
                .collect();
            songs = Value::Array(list).to_string();
        }
        data.insert("playlistName".into(), playlist_name);
        data.insert("taskIdForLog".into(), json!(""));
        data.insert("songs".into(), json!(songs));
    }
    Ok(data)
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = build(&query)?;
    request
        .request("/api/playlist/import/name/task/create", data, create_option(&query, ""))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tm(year: i32, mon: i32, day: i32, hour: i32, min: i32, sec: i32) -> libc::tm {
        let mut t: libc::tm = unsafe { std::mem::zeroed() };
        t.tm_year = year - 1900;
        t.tm_mon = mon - 1;
        t.tm_mday = day;
        t.tm_hour = hour;
        t.tm_min = min;
        t.tm_sec = sec;
        t
    }

    #[test]
    fn default_playlist_name_matches_js_locale_string_format() {
        assert_eq!(
            format_locale_datetime(&tm(2026, 1, 5, 0, 4, 5), false),
            "1/5/2026, 12:04:05 AM"
        );
        assert_eq!(
            format_locale_datetime(&tm(2026, 1, 5, 12, 4, 5), false),
            "1/5/2026, 12:04:05 PM"
        );
        assert_eq!(
            format_locale_datetime(&tm(2026, 12, 27, 11, 4, 5), false),
            "12/27/2026, 11:04:05 AM"
        );
        assert_eq!(
            format_locale_datetime(&tm(2026, 1, 5, 0, 4, 5), true),
            "2026/1/5 00:04:05"
        );
        assert!(default_playlist_name().starts_with("导入音乐 "));
    }

    #[test]
    fn invalid_or_non_array_json_is_upstream_404() {
        for raw in ["bad", "{}", "null", "123", "\"x\""] {
            let err = parse_json_array(raw).unwrap_err();
            assert_eq!(err.status, 404, "{raw}");
            assert!(err.body.is_null());
        }
        assert_eq!(parse_json_array("[]").unwrap().len(), 0);
    }

    #[test]
    fn native_array_and_object_fields_follow_js_truthiness() {
        // local: [] 真值 → JSON.parse("") 抛错 → 404
        let mut q = Query::default();
        q.raw_body.insert("local".into(), json!([]));
        assert_eq!(build(&q).unwrap_err().status, 404);

        // text: [] 真值 → String([]) === ""，仍生成 rpc 链接；playlistName 保留原生类型
        let mut q = Query::default();
        q.raw_body.insert("text".into(), json!([]));
        q.raw_body.insert("playlistName".into(), json!({"n": "x"}));
        let data = build(&q).expect("text branch");
        assert_eq!(data["playlistName"], json!({"n": "x"}));
        let songs: Value = serde_json::from_str(data["songs"].as_str().unwrap()).unwrap();
        assert_eq!(songs[0]["name"], json!({"n": "x"}));
        assert_eq!(songs[0]["url"], "rpc://playlist/import?text=");

        // link: {} 真值 → JSON.parse("[object Object]") 抛错 → 404
        let mut q = Query::default();
        q.raw_body.insert("link".into(), json!({}));
        assert_eq!(build(&q).unwrap_err().status, 404);
    }
}
