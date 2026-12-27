//! 对应 `@neteasecloudmusicapienhanced/unblockmusic-utils` 0.4.6 的解灰匹配逻辑：
//! 直接音源（byfuns/ddyr/gdmusic/msls/oi/qijieya）与 `unm`（pyncmd/bodian/qq）。
use crate::util::index::{encode_uri_component, js_parse_int, js_string, now_ms};
use rand::Rng;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/121.0.0.0 Safari/537.36";

fn module_timeout() -> Duration {
    let raw = std::env::var("UNBLOCK_MODULE_TIMEOUT_MS")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok());
    match raw {
        Some(v) if v.is_finite() && v > 0.0 => {
            let clamped = v.clamp(100.0, 30000.0);
            Duration::from_millis(clamped as u64)
        }
        _ => Duration::from_millis(5000),
    }
}

fn env_truthy(name: &str) -> bool {
    std::env::var(name).map(|v| !v.is_empty()).unwrap_or(false)
}

fn env_is_true(name: &str) -> bool {
    std::env::var(name)
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn client_with_timeout(timeout: Duration, redirects: bool) -> reqwest::Client {
    let mut b = reqwest::Client::builder().timeout(timeout);
    if !redirects {
        b = b.redirect(reqwest::redirect::Policy::none());
    }
    b.build().unwrap_or_else(|_| reqwest::Client::new())
}

fn default_headers(rb: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    rb.header("accept", "application/json, text/plain, */*")
        .header("accept-language", "zh-CN,zh;q=0.9")
        .header("user-agent", UA)
}

fn parse_axios_data(text: &str) -> Value {
    serde_json::from_str::<Value>(text).unwrap_or_else(|_| Value::String(text.to_string()))
}

struct UnmInfo {
    id: String,
    name: String,
    duration: Option<f64>,
    album_name: Option<String>,
    artists: Vec<(String, String)>,
    keyword: String,
}

#[derive(Clone)]
struct Candidate {
    id: String,
    duration: Option<f64>,
}

fn select_candidate(list: &[Candidate], duration: Option<f64>) -> Option<&Candidate> {
    for song in list.iter().take(5) {
        if let (Some(sd), Some(d)) = (song.duration, duration) {
            if sd != 0.0 && (sd - d).abs() < 5000.0 {
                return Some(song);
            }
        }
    }
    list.first()
}

fn cleanup_name(name: &str) -> String {
    static RES: OnceLock<Vec<Regex>> = OnceLock::new();
    let res = RES.get_or_init(|| {
        vec![
            Regex::new(r"（\s*cover[:：\s][^）]+）").unwrap(),
            Regex::new(r"(?i)\(\s*cover[:：\s][^)]+\)").unwrap(),
            Regex::new(r"（\s*翻自[:：\s][^）]+）").unwrap(),
            Regex::new(r"(?i)\(\s*翻自[:：\s][^)]+\)").unwrap(),
        ]
    });
    let mut s = name.to_string();
    for re in res {
        s = re.replace(&s, "").into_owned();
    }
    s
}

fn format_find_info(data: &Value) -> Option<UnmInfo> {
    let obj = data.as_object()?;
    let id = obj.get("id")?;
    let id_str = js_string(id);
    let name = cleanup_name(obj.get("name").and_then(Value::as_str).unwrap_or(""));
    if name.is_empty() {
        return None;
    }
    let duration = obj.get("duration").and_then(Value::as_f64);
    let album_name = obj
        .get("album")
        .and_then(Value::as_object)
        .and_then(|a| a.get("name"))
        .and_then(Value::as_str)
        .map(|s| s.to_string());
    let artists_arr = obj.get("artists").and_then(Value::as_array)?;
    let mut artists = Vec::new();
    for a in artists_arr {
        let ao = a.as_object()?;
        let aid = ao.get("id").cloned().unwrap_or(Value::Null);
        let aname = ao.get("name").and_then(Value::as_str)?.to_string();
        artists.push((js_string(&aid), aname));
    }
    let names: Vec<&str> = artists.iter().map(|(_, n)| n.as_str()).collect();
    let mut limited: Vec<&str> = Vec::new();
    if !names.is_empty() {
        limited.push(names[0]);
        let len_now = |v: &Vec<&str>| v.iter().map(|s| s.len()).sum::<usize>();
        for token in names.iter().skip(1) {
            if len_now(&limited) > 15 {
                break;
            }
            limited.push(token);
        }
    }
    let mut keyword = format!("{name} - {}", limited.join(" / "));
    if env_is_true("SEARCH_ALBUM") {
        if let Some(album) = &album_name {
            if album != &name {
                keyword.push(' ');
                keyword.push_str(album);
            }
        }
    }
    Some(UnmInfo {
        id: id_str,
        name,
        duration,
        album_name,
        artists,
        keyword,
    })
}

static FIND_CACHE: OnceLock<Mutex<HashMap<String, (UnmInfo, u64)>>> = OnceLock::new();

async fn find_song(id: &str) -> Option<UnmInfo> {
    let no_cache = std::env::var("NO_CACHE")
        .map(|v| v == "true")
        .unwrap_or(false);
    if !no_cache {
        let cache = FIND_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let now = now_ms() as u64;
        let mut map = cache.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, (_, exp)| *exp > now);
        if let Some((info, _)) = map.get(id) {
            return Some(UnmInfo {
                id: info.id.clone(),
                name: info.name.clone(),
                duration: info.duration,
                album_name: info.album_name.clone(),
                artists: info.artists.clone(),
                keyword: info.keyword.clone(),
            });
        }
    }
    let client = client_with_timeout(Duration::from_secs(10), true);
    let url = format!("https://music.163.com/api/song/detail?ids=[{id}]");
    let resp = default_headers(client.get(&url)).send().await.ok()?;
    let text = resp.text().await.ok()?;
    let body = parse_axios_data(&text);
    let song = body.get("songs")?.as_array()?.first()?;
    let info = format_find_info(song)?;
    if !no_cache {
        let cache = FIND_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let now = now_ms() as u64;
        let mut map = cache.lock().unwrap_or_else(|e| e.into_inner());
        map.insert(
            id.to_string(),
            (
                UnmInfo {
                    id: info.id.clone(),
                    name: info.name.clone(),
                    duration: info.duration,
                    album_name: info.album_name.clone(),
                    artists: info.artists.clone(),
                    keyword: info.keyword.clone(),
                },
                now + 30 * 60 * 1000,
            ),
        );
    }
    Some(info)
}

async fn byfuns(id: &str) -> Option<String> {
    let br = if std::env::var("DISABLE_FLAC")
        .map(|v| v == "true")
        .unwrap_or(false)
    {
        "exhigh"
    } else {
        "lossless"
    };
    let client = client_with_timeout(module_timeout(), false);
    let url = format!("https://api.byfuns.top/1/?id={id}&level={br}");
    let resp = default_headers(client.get(&url)).send().await.ok()?;
    let status = resp.status().as_u16();
    if !(200..400).contains(&status) {
        return None;
    }
    if let Some(loc) = resp.headers().get("location").and_then(|v| v.to_str().ok()) {
        return Some(loc.to_string());
    }
    let text = resp.text().await.ok()?;
    let trimmed = text.trim();
    if trimmed.starts_with("http") {
        Some(trimmed.to_string())
    } else {
        None
    }
}

async fn ddyr(id: &str) -> Option<String> {
    let br = if std::env::var("DISABLE_FLAC")
        .map(|v| v == "true")
        .unwrap_or(false)
    {
        "standard"
    } else {
        "hires"
    };
    let client = client_with_timeout(module_timeout(), true);
    let url = format!("https://yy.zddyr.top/lx/api/?source=netease&songmid={id}&quality={br}");
    let resp = default_headers(client.get(&url)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let data = parse_axios_data(&text);
    if !is_truthy(&data) {
        return None;
    }
    data.get("url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn is_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

async fn gdmusic(id: &str) -> Option<String> {
    let br = if std::env::var("DISABLE_FLAC")
        .map(|v| v == "true")
        .unwrap_or(false)
    {
        "320"
    } else {
        "999"
    };
    let client = client_with_timeout(module_timeout(), true);
    let url =
        format!("https://music-api.gdstudio.xyz/api.php?types=url&source=netease&id={id}&br={br}");
    let resp = default_headers(client.get(&url)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let data = parse_axios_data(&text);
    if data.is_object() {
        data.get("url")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
    } else {
        None
    }
}

async fn msls_or_qijieya(url: &str) -> Option<String> {
    let no_redirect = client_with_timeout(module_timeout(), false);
    let first = default_headers(no_redirect.get(url)).send().await;
    if let Ok(resp) = first {
        let status = resp.status().as_u16();
        if (200..400).contains(&status) {
            if let Some(loc) = resp.headers().get("location").and_then(|v| v.to_str().ok()) {
                return Some(loc.to_string());
            }
            let text = resp.text().await.ok()?;
            let data = parse_axios_data(&text);
            if let Some(obj) = data.as_object() {
                if let Some(u) = obj.get("url").and_then(Value::as_str) {
                    if !u.is_empty() {
                        return Some(u.to_string());
                    }
                }
            }
            return None;
        }
    }
    // 第一次请求抛错（网络错误 / 非 2xx）时，上游去掉 maxRedirects=0 重试一次。
    let follow = client_with_timeout(module_timeout(), true);
    let resp = default_headers(follow.get(url)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let data = parse_axios_data(&text);
    if let Value::String(s) = data {
        if s.starts_with("http") {
            return Some(s);
        }
    }
    None
}

async fn oi(id: &str) -> Option<String> {
    let client = client_with_timeout(module_timeout(), true);
    let url = format!("https://oiapi.net/api/Music_163?id={id}");
    let resp = default_headers(client.get(&url)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let data = parse_axios_data(&text);
    if !is_truthy(&data) {
        return None;
    }
    data.get("data")?
        .as_array()?
        .first()?
        .get("url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

// --------------------------------------------------------------------- UNM

async fn pyncmd_unm(info: &UnmInfo) -> Option<String> {
    let br = if env_is_true("ENABLE_FLAC") {
        "999"
    } else {
        "320"
    };
    let client = client_with_timeout(Duration::from_secs(10), true);
    let url = format!(
        "https://music-api.gdstudio.xyz/api.php?types=url&source=netease&id={}&br={br}",
        info.id
    );
    let resp = default_headers(client.get(&url)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let data = parse_axios_data(&text);
    let obj = data.as_object()?;
    let br = match obj.get("br") {
        Some(Value::Number(n)) => n.as_f64()?,
        Some(Value::String(s)) => s.trim().parse::<f64>().ok()?,
        _ => return None,
    };
    if br <= 0.0 || br.is_nan() {
        return None;
    }
    obj.get("url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

static BODIAN_DEVICE_ID: OnceLock<String> = OnceLock::new();

fn bodian_device_id() -> &'static str {
    BODIAN_DEVICE_ID.get_or_init(|| {
        let n = rand::thread_rng().gen_range(0..=100_000_000_000u64);
        n.to_string()
    })
}

fn bodian_format(song: &Value) -> Option<Candidate> {
    let obj = song.as_object()?;
    let rid = obj.get("MUSICRID").and_then(Value::as_str).unwrap_or("");
    let id = rid.rsplit('_').next().unwrap_or("").to_string();
    let duration = obj
        .get("DURATION")
        .and_then(|v| match v {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        })
        .map(|v| v * 1000.0);
    Some(Candidate { id, duration })
}

fn generate_bodian_sign(input: &str) -> String {
    let pathname = reqwest::Url::parse(input)
        .map(|u| u.path().to_string())
        .unwrap_or_else(|_| "/api/play/music/v2/audioUrl".into());
    let mut s = format!("{input}&timestamp={}", now_ms());
    let q = s.split_once('?').map(|(_, q)| q).unwrap_or("");
    let alnum: Vec<char> = q.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let mut sorted = alnum;
    sorted.sort_unstable();
    let filtered: String = sorted.into_iter().collect();
    let data = format!("kuwotest{filtered}{pathname}");
    let md5 = crate::util::crypto::md5_hex(data.as_bytes());
    s.push_str("&sign=");
    s.push_str(&md5);
    s
}

async fn bodian_track(id: &str) -> Option<String> {
    let client = client_with_timeout(Duration::from_secs(10), true);
    let adurl = "http://bd-api.kuwo.cn/api/service/advert/watch?uid=-1&token=&timestamp=1724306124436&sign=15a676d66285117ad714e8c8371691da";
    let body = json!({ "type": 5, "subType": 5, "musicId": 0, "adToken": "" }).to_string();
    let ad_resp = client
        .post(adurl)
        .header("user-agent", "Dart/2.19 (dart:io)")
        .header("plat", "ar")
        .header("channel", "aliopen")
        .header("devid", bodian_device_id())
        .header("ver", "3.9.0")
        .header("host", "bd-api.kuwo.cn")
        .header("qimei36", "1e9970cbcdc20a031dee9f37100017e1840e")
        .header("content-type", "application/json; charset=utf-8")
        .body(body)
        .send()
        .await
        .ok()?;
    let _ = ad_resp.text().await;

    let br_quality = if env_is_true("ENABLE_FLAC") {
        "2000kflac"
    } else {
        "320kmp3"
    };
    let raw_path =
        format!("http://bd-api.kuwo.cn/api/play/music/v2/audioUrl?&br={br_quality}&musicId={id}");
    let audio_url = generate_bodian_sign(&raw_path);
    let resp = client
        .get(&audio_url)
        .header("user-agent", "Dart/2.19 (dart:io)")
        .header("plat", "ar")
        .header("channel", "aliopen")
        .header("devid", bodian_device_id())
        .header("ver", "3.9.0")
        .header("host", "bd-api.kuwo.cn")
        .header("X-Forwarded-For", "1.0.1.114")
        .send()
        .await
        .ok()?;
    let text = resp.text().await.ok()?;
    let json_body: Value = serde_json::from_str(&text).ok()?;
    if json_body.get("code").and_then(Value::as_i64) != Some(200)
        || !json_body.get("data").map(Value::is_object).unwrap_or(false)
    {
        return None;
    }
    json_body
        .pointer("/data/audioUrl")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

async fn bodian_unm(info: &UnmInfo) -> Option<String> {
    let client = client_with_timeout(Duration::from_secs(10), true);
    let keyword = encode_uri_component(&info.keyword.replacen(" - ", " ", 1));
    let search_url = format!(
        "http://search.kuwo.cn/r.s?&correct=1&vipver=1&stype=comprehensive&encoding=utf8&rformat=json&mobi=1&show_copyright_off=1&searchapi=6&all={keyword}"
    );
    let resp = default_headers(client.get(&search_url)).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    let json_body: Value = serde_json::from_str(&text).ok()?;
    let list_val = json_body
        .pointer("/content/1/musicpage/abslist")
        .and_then(Value::as_array)?;
    if list_val.is_empty() {
        return None;
    }
    let list: Vec<Candidate> = list_val.iter().filter_map(bodian_format).collect();
    let matched = select_candidate(&list, info.duration)?;
    bodian_track(&matched.id).await
}

static QQ_COOKIE: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn qq_cookie_state() -> &'static Mutex<Option<String>> {
    QQ_COOKIE.get_or_init(|| {
        let cookie = std::env::var("NEW_QQ_COOKIE")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| std::env::var("QQ_COOKIE").ok().filter(|s| !s.is_empty()));
        Mutex::new(cookie)
    })
}

fn qq_current_cookie() -> Option<String> {
    qq_cookie_state()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

fn regex_capture_first(s: &str, pattern: &str) -> Option<String> {
    let re = Regex::new(pattern).ok()?;
    re.captures(s)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

async fn refresh_qq_cookie() {
    let Some(cookie) = qq_current_cookie() else {
        return;
    };
    let refresh_token =
        regex_capture_first(&cookie, r"qqrefresh_token=([^;]*)").unwrap_or_default();
    let musickey = regex_capture_first(&cookie, r"qqmusic_key=([^;]*)").unwrap_or_default();
    let musicid: i64 = regex_capture_first(&cookie, r"uin=(\d+)")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let body = json!({
        "req": {
            "module": "music.login.LoginServer",
            "method": "Login",
            "param": {
                "refresh_token": refresh_token,
                "musickey": musickey,
                "musicid": musicid,
            },
        },
    })
    .to_string();
    let client = client_with_timeout(Duration::from_secs(10), true);
    let resp = match client
        .post("https://u.y.qq.com/cgi-bin/musicu.fcg")
        .header("Cookie", &cookie)
        .header("Content-Type", "application/json")
        .body(body)
        .send()
        .await
    {
        Ok(r) => r,
        Err(_) => return,
    };
    let text = match resp.text().await {
        Ok(t) => t,
        Err(_) => return,
    };
    let json_body: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return,
    };
    let data = json_body.pointer("/req/data").cloned().unwrap_or(json!({}));
    let Some(new_musickey) = data.get("musickey").and_then(Value::as_str) else {
        return;
    };
    let Some(create_time_val) = data.get("musickeyCreateTime") else {
        return;
    };
    if new_musickey.is_empty() || create_time_val.is_null() {
        return;
    }
    let create_time = js_string(create_time_val);
    let re1 = Regex::new(r"(qqmusic_key=)[^;]*").unwrap();
    let re2 = Regex::new(r"(qm_keyst=)[^;]*").unwrap();
    let re3 = Regex::new(r"(psrf_musickey_createtime=)[^;]*").unwrap();
    let new_cookie = re1
        .replace(&cookie, format!("${{1}}{new_musickey}").as_str())
        .into_owned();
    let new_cookie = re2
        .replace(&new_cookie, format!("${{1}}{new_musickey}").as_str())
        .into_owned();
    let new_cookie = re3
        .replace(&new_cookie, format!("${{1}}{create_time}").as_str())
        .into_owned();
    *qq_cookie_state().lock().unwrap_or_else(|e| e.into_inner()) = Some(new_cookie);
}

fn qq_headers(rb: reqwest::RequestBuilder, cookie: Option<&str>) -> reqwest::RequestBuilder {
    let mut rb = default_headers(rb)
        .header("origin", "http://y.qq.com/")
        .header("referer", "http://y.qq.com/");
    if let Some(c) = cookie {
        rb = rb.header("cookie", c);
    }
    rb
}

fn qq_record_format(song: &Value) -> Option<(String, Candidate)> {
    let obj = song.as_object()?;
    let mid = obj.get("mid").and_then(Value::as_str)?.to_string();
    let interval = obj.get("interval").and_then(Value::as_f64);
    Some((
        mid.clone(),
        Candidate {
            id: mid,
            duration: interval.map(|v| v * 1000.0),
        },
    ))
}

async fn qq_track_mid(
    mid: &str,
    format: Option<(&str, &str)>,
    cookie: Option<&str>,
) -> Option<String> {
    let uin = cookie
        .and_then(|c| regex_capture_first(c, r"uin=(\d+)"))
        .unwrap_or_else(|| "0".to_string());
    let guid = rand::thread_rng().gen_range(0..=10_000_000u64).to_string();
    let filename = match format {
        Some((prefix, ext)) => json!([format!("{prefix}{mid}{ext}")]),
        None => Value::Null,
    };
    let data = json!({
        "req_0": {
            "module": "vkey.GetVkeyServer",
            "method": "CgiGetVkey",
            "param": {
                "guid": guid,
                "loginflag": 1,
                "filename": filename,
                "songmid": [mid],
                "songtype": [0],
                "uin": uin,
                "platform": "20",
            },
        },
    })
    .to_string();
    let url = format!(
        "https://u.y.qq.com/cgi-bin/musicu.fcg?data={}",
        encode_uri_component(&data)
    );
    let client = client_with_timeout(Duration::from_secs(10), true);
    let resp = qq_headers(client.get(&url), cookie).send().await.ok()?;
    let text = resp.text().await.ok()?;
    let json_body: Value = serde_json::from_str(&text).ok()?;
    let sip = json_body
        .pointer("/req_0/data/sip/0")
        .and_then(Value::as_str)?;
    let purl = json_body
        .pointer("/req_0/data/midurlinfo/0/purl")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let playurl = format!("{sip}{purl}");
    let check_client = client_with_timeout(Duration::from_secs(10), true);
    let resp = check_client
        .get(&playurl)
        .header("range", "bytes=0-8191")
        .header("accept-encoding", "identity")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    Some(playurl)
}

async fn qq_unm(info: &UnmInfo) -> Option<String> {
    let cookie = qq_current_cookie();
    if let Some(c) = &cookie {
        let ct = regex_capture_first(c, r"musickey_createtime=(\d+)").unwrap_or_default();
        if !ct.is_empty() {
            let create_time = js_parse_int(&ct).unwrap_or(0.0) as i64 + 259200;
            let now = (now_ms() / 1000) as i64;
            if create_time - now < 600 {
                tokio::spawn(refresh_qq_cookie());
            }
        }
    }
    let client = client_with_timeout(Duration::from_secs(10), true);
    let data = json!({
        "search": {
            "method": "DoSearchForQQMusicDesktop",
            "module": "music.search.SearchCgiService",
            "param": {
                "num_per_page": 5,
                "page_num": 1,
                "query": info.keyword,
                "search_type": 0,
            },
        },
    })
    .to_string();
    let url = format!(
        "https://u.y.qq.com/cgi-bin/musicu.fcg?data={}",
        encode_uri_component(&data)
    );
    let resp = qq_headers(client.get(&url), cookie.as_deref())
        .send()
        .await
        .ok()?;
    let text = resp.text().await.ok()?;
    let json_body: Value = serde_json::from_str(&text).ok()?;
    let list_val = json_body
        .pointer("/search/data/body/song/list")
        .and_then(Value::as_array)?;
    let list: Vec<Candidate> = list_val
        .iter()
        .filter_map(|s| qq_record_format(s).map(|(_, c)| c))
        .collect();
    let matched = select_candidate(&list, info.duration)?;
    let mid = matched.id.clone();

    let enable_flac = env_is_true("ENABLE_FLAC");
    let start_idx = if cookie.is_some() {
        if enable_flac {
            0
        } else {
            1
        }
    } else {
        2
    };
    let formats: Vec<Option<(&str, &str)>> = vec![
        Some(("F000", ".flac")),
        Some(("M800", ".mp3")),
        Some(("M500", ".mp3")),
        None,
    ];
    let selected = formats[start_idx..].to_vec();
    let mut handles = Vec::new();
    for fmt in selected {
        let mid2 = mid.clone();
        let cookie2 = cookie.clone();
        handles.push(tokio::spawn(async move {
            qq_track_mid(&mid2, fmt, cookie2.as_deref()).await
        }));
    }
    for h in handles {
        if let Ok(Some(url)) = h.await {
            if !url.is_empty() {
                return Some(url);
            }
        }
    }
    None
}

fn mp3_bitrate_table(version: u8, layer: u8, index: usize) -> Option<i64> {
    const T: [[Option<i64>; 16]; 3] = [
        [
            None,
            Some(32),
            Some(40),
            Some(48),
            Some(56),
            Some(64),
            Some(80),
            Some(96),
            Some(112),
            Some(128),
            Some(160),
            Some(192),
            Some(224),
            Some(256),
            Some(320),
            None,
        ],
        [
            None,
            Some(32),
            Some(48),
            Some(56),
            Some(64),
            Some(80),
            Some(96),
            Some(112),
            Some(128),
            Some(160),
            Some(192),
            Some(224),
            Some(256),
            Some(320),
            Some(384),
            None,
        ],
        [
            None,
            Some(32),
            Some(64),
            Some(96),
            Some(128),
            Some(160),
            Some(192),
            Some(224),
            Some(256),
            Some(288),
            Some(320),
            Some(352),
            Some(384),
            Some(416),
            Some(448),
            None,
        ],
    ];
    const T2_3: [Option<i64>; 16] = [
        None,
        Some(32),
        Some(48),
        Some(56),
        Some(64),
        Some(80),
        Some(96),
        Some(112),
        Some(128),
        Some(144),
        Some(160),
        Some(176),
        Some(192),
        Some(224),
        Some(256),
        None,
    ];
    const T2_2: [Option<i64>; 16] = [
        None,
        Some(8),
        Some(16),
        Some(24),
        Some(32),
        Some(40),
        Some(48),
        Some(56),
        Some(64),
        Some(80),
        Some(96),
        Some(112),
        Some(128),
        Some(144),
        Some(160),
        None,
    ];
    if index >= 16 {
        return None;
    }
    match version {
        3 => match layer {
            3 => T[0][index],
            2 => T[1][index],
            1 => T[2][index],
            _ => None,
        },
        2 => match layer {
            3 => T2_3[index],
            2 | 1 => T2_2[index],
            _ => None,
        },
        0 => match layer {
            3 => T2_3[index],
            2 | 1 => T2_2[index],
            _ => None,
        },
        _ => None,
    }
}

fn decode_audio_bitrate(buffer: &[u8]) -> Option<i64> {
    if buffer.starts_with(b"fLaC") {
        return Some(999);
    }
    let mut pointer = 0usize;
    if buffer.starts_with(b"ID3") {
        pointer = 6;
        if buffer.len() < pointer + 4 {
            return None;
        }
        let mut size: u64 = 0;
        for index in 0..4usize {
            let value = buffer[pointer + index] as u64 & 0x7f;
            size = (size + value) << (7 * (3 - index));
        }
        pointer = (10u64 + size) as usize;
    }
    if pointer + 4 > buffer.len() {
        return None;
    }
    let header = &buffer[pointer..pointer + 4];
    if header[0] == 0xff
        && ((header[1] >> 5) & 0x7) == 0x7
        && ((header[1] >> 1) & 0x3) != 0
        && ((header[2] >> 4) & 0xf) != 0xf
        && ((header[2] >> 2) & 0x3) != 0x3
    {
        let version = (header[1] >> 3) & 0x3;
        let layer = (header[1] >> 1) & 0x3;
        let bitrate_index = (header[2] >> 4) as usize;
        return mp3_bitrate_table(version, layer, bitrate_index);
    }
    None
}

struct CheckedAudio {
    url: String,
    br: Option<f64>,
}

async fn unm_check(url: &str) -> Option<CheckedAudio> {
    let is_host = |host: &str| url.contains(host);
    let client = client_with_timeout(Duration::from_secs(10), true);
    let mut rb = client
        .get(url)
        .header("range", "bytes=0-8191")
        .header("accept-encoding", "identity");
    if is_host("bilivideo.com") || is_host("upos-hz-mirrorakam.akamaized.net") {
        rb = rb.header("referer", "https://www.bilibili.com/");
    }
    let resp = rb.send().await.ok()?;
    if !(200..300).contains(&resp.status().as_u16()) {
        return None;
    }
    let final_url = resp.url().to_string();
    let content_length = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let bytes = resp.bytes().await.ok()?;

    let mut br = decode_audio_bitrate(&bytes)
        .filter(|b| *b > 0)
        .map(|b| b as f64 * 1000.0);
    if br.is_none() {
        if is_host("qq.com") && final_url.contains(".m4a") {
            br = Some(96000.0);
        }
        if is_host("bilivideo.com") && final_url.contains(".m4a") {
            br = Some(192000.0);
        }
        if is_host("googlevideo.com") {
            br = Some(128000.0);
        }
    }
    if content_length.as_deref() != Some("8192") {
        return None;
    }
    Some(CheckedAudio { url: final_url, br })
}

async fn unm_get_audio(source: &str, info: &UnmInfo) -> Option<CheckedAudio> {
    let url = match source {
        "pyncmd" => pyncmd_unm(info).await,
        "bodian" => bodian_unm(info).await,
        "qq" => qq_unm(info).await,
        _ => None,
    }?;
    unm_check(&url).await
}

async fn unm_match_inner(id: String) -> Option<String> {
    let info = find_song(&id).await?;
    let candidates = ["pyncmd", "bodian", "qq"];
    if env_truthy("SELECT_MAX_BR") {
        let mut handles = Vec::new();
        for source in candidates {
            let info2 = UnmInfo {
                id: info.id.clone(),
                name: String::new(),
                duration: info.duration,
                album_name: None,
                artists: Vec::new(),
                keyword: info.keyword.clone(),
            };
            handles.push(tokio::spawn(
                async move { unm_get_audio(source, &info2).await },
            ));
        }
        let mut results: Vec<Option<CheckedAudio>> = Vec::new();
        for h in handles {
            results.push(h.await.ok().flatten());
        }
        let mut best: Option<CheckedAudio> = None;
        for item in results.into_iter().flatten() {
            match &best {
                None => best = Some(item),
                Some(cur) => {
                    let a = cur.br.unwrap_or(0.0);
                    let b = item.br.unwrap_or(0.0);
                    if a < b {
                        best = Some(item);
                    }
                }
            }
        }
        return best.map(|s| s.url);
    }
    if env_truthy("FOLLOW_SOURCE_ORDER") {
        for source in candidates {
            if let Some(found) = unm_get_audio(source, &info).await {
                return Some(found.url);
            }
        }
        return None;
    }
    let (tx, mut rx) = tokio::sync::mpsc::channel(3);
    for source in candidates {
        let tx = tx.clone();
        let info2 = UnmInfo {
            id: info.id.clone(),
            name: String::new(),
            duration: info.duration,
            album_name: None,
            artists: Vec::new(),
            keyword: info.keyword.clone(),
        };
        tokio::spawn(async move {
            let res = unm_get_audio(source, &info2).await;
            let _ = tx.send(res).await;
        });
    }
    drop(tx);
    while let Some(item) = rx.recv().await {
        if let Some(audio) = item {
            return Some(audio.url);
        }
    }
    None
}

async fn unm_source(id: &str) -> Option<String> {
    let id = id.to_string();
    tokio::time::timeout(module_timeout(), unm_match_inner(id))
        .await
        .unwrap_or_default()
}

pub const SOURCES: &[&str] = &["byfuns", "ddyr", "gdmusic", "msls", "oi", "qijieya", "unm"];

async fn call_source(source: &'static str, id: &str) -> Option<String> {
    let fut = async move {
        match source {
            "byfuns" => byfuns(id).await,
            "ddyr" => ddyr(id).await,
            "gdmusic" => gdmusic(id).await,
            "msls" => msls_or_qijieya(&format!("https://api.msls1441.com/?type=url&id={id}")).await,
            "oi" => oi(id).await,
            "qijieya" => {
                msls_or_qijieya(&format!("https://api.qijieya.cn/meting/?type=url&id={id}")).await
            }
            "unm" => unm_source(id).await,
            _ => None,
        }
    };
    tokio::time::timeout(module_timeout(), fut)
        .await
        .unwrap_or_default()
}

/// 对应 unblockmusic-utils `matchID(id, source)` 的有效结果（只返回可用 URL）。
pub async fn match_url(id: &str, source: Option<&str>) -> Option<String> {
    if id.is_empty() {
        return None;
    }
    if let Some(src) = source.filter(|s| !s.is_empty()) {
        let &known = SOURCES.iter().find(|s| **s == src)?;
        return call_source(known, id).await;
    }
    let id_owned = id.to_string();
    let mut handles = Vec::new();
    for source in SOURCES {
        let id2 = id_owned.clone();
        handles.push(tokio::spawn(async move { call_source(source, &id2).await }));
    }
    for h in handles {
        if let Ok(Some(url)) = h.await {
            if !url.is_empty() {
                return Some(url);
            }
        }
    }
    None
}
