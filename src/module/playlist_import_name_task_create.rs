//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_import_name_task_create.js`。
//! 歌单导入-元数据/文字/链接导入。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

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

fn default_playlist_name() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as libc::time_t)
        .unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `secs` 与输出 `tm` 都是有效的栈上指针，localtime_r 只写入 `tm`。
    unsafe {
        libc::localtime_r(&secs, &mut tm);
    }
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
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut data = obj(json!({ "importStarPlaylist": query.or("importStarPlaylist", json!(false)) }));
    if let Some(local) = query.truthy("local") {
        let parsed: serde_json::Value = serde_json::from_str(local)
            .map_err(|e| crate::util::request::Answer::error(500, e.to_string()))?;
        let songs: Vec<serde_json::Value> = parsed
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|e| {
                        let mut m = serde_json::Map::new();
                        if let Some(v) = e.get("name") { m.insert("songName".into(), v.clone()); }
                        if let Some(v) = e.get("artist") { m.insert("artistName".into(), v.clone()); }
                        if let Some(v) = e.get("album") { m.insert("albumName".into(), v.clone()); }
                        serde_json::Value::Object(m)
                    })
                    .collect()
            })
            .unwrap_or_default();
        data.insert("multiSongs".into(), json!(serde_json::Value::Array(songs).to_string()));
    } else {
        let playlist_name = query
            .truthy("playlistName")
            .map(str::to_string)
            .unwrap_or_else(default_playlist_name);
        let mut songs = String::new();
        if let Some(text) = query.truthy("text") {
            let url = encode_uri(&format!("rpc://playlist/import?text={text}"));
            songs = json!([{ "name": playlist_name, "type": "", "url": url }]).to_string();
        }
        if let Some(link) = query.truthy("link") {
            let parsed: serde_json::Value = serde_json::from_str(link)
                .map_err(|e| crate::util::request::Answer::error(500, e.to_string()))?;
            let list: Vec<serde_json::Value> = parsed
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|e| {
                            let url = encode_uri(crate::util::index::js_string(e).as_str());
                            json!({ "name": playlist_name, "type": "", "url": url })
                        })
                        .collect()
                })
                .unwrap_or_default();
            songs = serde_json::Value::Array(list).to_string();
        }
        data.insert("playlistName".into(), json!(playlist_name));
        data.insert("taskIdForLog".into(), json!(""));
        data.insert("songs".into(), json!(songs));
    }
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
}
