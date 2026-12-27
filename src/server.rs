//! 对应 NeteaseCloudMusicApi 的 `server.js`：HTTP 路由、把 query/body/cookie 合并成 `Query`、
//! 分发给模块、转发 `Set-Cookie`，以及统一的错误响应格式。
//!
//! 与上游的差异（已记录）：没有静态页面、没有 CORS 中间件、GET 响应缓存是白名单制
//!（见 `CACHEABLE_ROUTES`，不是上游的全量两分钟；服务只监听本机回环地址，仅供 App 使用）。

use crate::module::{registry, ModuleFn};
use crate::util::index::{cookie_to_json, decode_uri_component, js_string, Cookie, Query};
use crate::util::request::{Answer, Request};
use axum::{
    body::{to_bytes, Body},
    extract::{Request as HttpRequest, State},
    http::{header, HeaderValue, Method, StatusCode},
    response::Response,
    Router,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct App {
    request: Request,
    routes: HashMap<String, ModuleFn>,
    /// 全小写的路由表：和 Express 默认一样，路由匹配不区分大小写（比如 `/digitalAlbum/purchased`）
    routes_ci: HashMap<String, ModuleFn>,
    cache: ResponseCache,
}

/// 默认缓存有效期，对应上游的 `cache('2 minutes')`
pub const DEFAULT_CACHE_TTL: Duration = Duration::from_secs(120);

/// 允许缓存的 GET 路由。比上游的「全部缓存」保守：只放读多写少、过期几分钟无所谓的接口。
/// 登录、点赞、游客注册、喜欢列表、播放地址等有状态或时效性强的接口一律不缓存。
const CACHEABLE_ROUTES: &[&str] = &[
    "/banner",
    "/personalized",
    "/toplist",
    "/search",
    "/search/hot",
    "/search/suggest",
    "/cloudsearch",
    "/search/default",
    "/search/hot/detail",
    "/search/multimatch",
    "/search/suggest/mobile",
    "/search/song/list/page",
    "/search/lyric",
    "/playlist/detail",
    "/playlist/track/all",
    "/album",
    "/song/detail",
    "/lyric",
    "/lyric/new",
    "/recommend/songs",
    "/comment/new",
    "/user/detail",
    // 首页区块和它们点进去的内容：读多写少，缓存两分钟没问题
    "/homepage/block/page",
    "/homepage/dragon/ball",
    "/program/recommend",
    "/personalized/newsong",
    "/personalized/djprogram",
    "/top/playlist",
    "/top/playlist/highquality",
    "/playlist/catlist",
    "/playlist/hot",
    "/style/list",
    "/style/detail",
    "/style/playlist",
    "/style/artist",
    "/style/song",
    "/dj/program/detail",
    "/dj/detail",
    "/dj/program",
    "/dj/program/toplist",
    "/dj/recommend",
    "/top/artists",
    "/toplist/artist",
    "/voicelist/detail",
    "/voicelist/list",
    // 广播电台的公共列表（正在播放的节目 currentinfo 时效性强，不缓存）
    // 话题（公共内容）。动态流 /event 和关注关系是个人数据，不缓存
    "/hot/topic",
    "/topic/detail",
    "/topic/detail/event/hot",
    // 播放页：歌曲的公共信息。不缓存的：artist/detail（含「是否已关注」，关注后要立刻变）、comment/music（点赞状态）、
    // mv/url 和 song/download/url/v1（地址会过期）、music/first/listen/info（个人数据）、两个写操作
    "/song/red/count",
    "/song/chorus",
    "/song/creators",
    "/song/wiki/summary",
    "/simi/song",
    "/simi/playlist",
    "/mv/detail",
    "/broadcast/category/region/get",
    "/broadcast/channel/list",
];

const CACHE_MAX_ENTRIES: usize = 256;

/// GET 响应缓存（对应上游的 apicache）。
/// 缓存键 = 路由 + 全部参数（含 `timestamp`，带它就等于绕过缓存）+ 登录身份（MUSIC_U），
/// 所以不同账号、游客和登录态之间不会串数据。带 Set-Cookie 或业务码不是 200 的响应不缓存。
pub struct ResponseCache {
    ttl: Duration,
    entries: Mutex<HashMap<String, (Instant, Answer)>>,
}

impl ResponseCache {
    pub fn new(ttl: Duration) -> Self {
        ResponseCache {
            ttl,
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn cacheable(&self, path: &str) -> bool {
        !self.ttl.is_zero() && CACHEABLE_ROUTES.contains(&path)
    }

    pub fn key(path: &str, query: &Query) -> String {
        let mut params: Vec<(&String, &String)> = query.params.iter().collect();
        params.sort();
        let params = params
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&");
        let identity = query
            .cookie
            .get("MUSIC_U")
            .map(|s| s.as_str())
            .unwrap_or("");
        format!("{path}?{params}|{identity}")
    }

    pub fn get(&self, key: &str) -> Option<Answer> {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(key) {
            Some((at, answer)) if at.elapsed() < self.ttl => Some(answer.clone()),
            Some(_) => {
                map.remove(key);
                None
            }
            None => None,
        }
    }

    pub fn put(&self, key: String, answer: &Answer) {
        let ok = answer.status == 200
            && answer.cookie.is_empty()
            && answer
                .body
                .get("code")
                .and_then(Value::as_i64)
                .map(|c| c == 200)
                .unwrap_or(true);
        if !ok || self.ttl.is_zero() {
            return;
        }
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() >= CACHE_MAX_ENTRIES && !map.contains_key(&key) {
            let ttl = self.ttl;
            map.retain(|_, (at, _)| at.elapsed() < ttl);
            if map.len() >= CACHE_MAX_ENTRIES {
                // 仍然满了：丢掉最旧的一条
                if let Some(oldest) = map
                    .iter()
                    .min_by_key(|(_, (at, _))| *at)
                    .map(|(k, _)| k.clone())
                {
                    map.remove(&oldest);
                }
            }
        }
        map.insert(key, (Instant::now(), answer.clone()));
    }
}

pub fn build_app(request: Request) -> Router {
    build_app_with(request, DEFAULT_CACHE_TTL)
}

/// `cache_ttl` 为 0 表示关闭响应缓存。
pub fn build_app_with(request: Request, cache_ttl: Duration) -> Router {
    let routes: HashMap<String, ModuleFn> = registry()
        .into_iter()
        .map(|(_, route, f)| (route, f))
        .collect();
    let routes_ci = routes.iter().map(|(r, f)| (r.to_lowercase(), *f)).collect();
    Router::new().fallback(handle).with_state(Arc::new(App {
        request,
        routes,
        routes_ci,
        cache: ResponseCache::new(cache_ttl),
    }))
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// 对应 npm `encodeurl`：保留合法的 `%XX` 和 URI 保留字符，其余字符按 encodeURI 规则编码。
fn encode_url(url: &str) -> String {
    fn is_hex(b: u8) -> bool {
        b.is_ascii_hexdigit()
    }
    fn push_pct(out: &mut String, b: u8) {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        out.push('%');
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    let mut out = String::with_capacity(url.len());
    let bytes = url.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'%' && i + 2 < bytes.len() && is_hex(bytes[i + 1]) && is_hex(bytes[i + 2]) {
            out.push('%');
            out.push(bytes[i + 1] as char);
            out.push(bytes[i + 2] as char);
            i += 3;
            continue;
        }
        if b.is_ascii() {
            let keep = b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'-' | b'_'
                        | b'.'
                        | b'!'
                        | b'~'
                        | b'*'
                        | b'\''
                        | b'('
                        | b')'
                        | b';'
                        | b','
                        | b'/'
                        | b'?'
                        | b':'
                        | b'@'
                        | b'&'
                        | b'='
                        | b'+'
                        | b'$'
                        | b'#'
                        | b'['
                        | b']'
                        | b'^'
                        | b'\\'
                        | b'|'
                );
            if keep {
                out.push(b as char);
            } else {
                push_pct(&mut out, b);
            }
            i += 1;
        } else {
            let ch = url[i..].chars().next().unwrap();
            for ub in ch.to_string().as_bytes() {
                push_pct(&mut out, *ub);
            }
            i += ch.len_utf8();
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RedirectFormat {
    Text,
    Html,
    Default,
}

/// 模拟 Express `res.format({ text, html, default })` 的 Accept 协商（`negotiator` 媒体类型优先级）。
fn redirect_format(accept: Option<&str>) -> RedirectFormat {
    struct Spec {
        q: f64,
        s: u8,
        o: usize,
    }
    fn offers_media(range: &str, offer: &str) -> Option<Spec> {
        let mut parts = range.split(';');
        let media = parts.next()?.trim();
        let (rtype, rsub) = media.split_once('/')?;
        let (rtype, rsub) = (
            rtype.trim().to_ascii_lowercase(),
            rsub.trim().to_ascii_lowercase(),
        );
        let (otype, osub) = offer.split_once('/').unwrap();
        let mut s = 0u8;
        if rtype == otype {
            s |= 4;
        } else if rtype != "*" {
            return None;
        }
        if rsub == osub {
            s |= 2;
        } else if rsub != "*" {
            return None;
        }
        let mut q = 1.0f64;
        let mut has_params = false;
        let mut params_match = true;
        for param in parts {
            let Some((k, v)) = param.split_once('=') else {
                continue;
            };
            let k = k.trim().to_ascii_lowercase();
            let v = v.trim().trim_matches('"');
            if k == "q" {
                q = v.parse::<f64>().unwrap_or(f64::NAN);
            } else {
                has_params = true;
                // 提供的两个媒体类型没有额外参数，只可能匹配通配参数
                if v != "*" {
                    params_match = false;
                }
            }
        }
        if has_params {
            if !params_match {
                return None;
            }
            s |= 1;
        }
        Some(Spec { q, s, o: 0 })
    }

    let Some(accept) = accept.filter(|a| !a.trim().is_empty()) else {
        return RedirectFormat::Text;
    };
    let ranges: Vec<&str> = accept.split(',').collect();
    let offers = [
        ("text/plain", RedirectFormat::Text),
        ("text/html", RedirectFormat::Html),
    ];
    let mut best: Option<(f64, u8, usize, usize, RedirectFormat)> = None;
    for (index, (offer, fmt)) in offers.iter().enumerate() {
        let mut chosen: Option<Spec> = None;
        for (range_index, range) in ranges.iter().enumerate() {
            let Some(mut spec) = offers_media(range, offer) else {
                continue;
            };
            spec.o = range_index;
            let better = match &chosen {
                None => true,
                Some(cur) => {
                    (spec.s > cur.s)
                        || (spec.s == cur.s && spec.q > cur.q)
                        || (spec.s == cur.s && spec.q == cur.q && spec.o > cur.o)
                }
            };
            if better {
                chosen = Some(spec);
            }
        }
        let Some(spec) = chosen else { continue };
        if spec.q.is_nan() || spec.q <= 0.0 {
            continue;
        }
        let candidate = (spec.q, spec.s, spec.o, index, *fmt);
        let better = match best {
            None => true,
            Some(cur) => {
                candidate.0 > cur.0
                    || (candidate.0 == cur.0 && candidate.1 > cur.1)
                    || (candidate.0 == cur.0 && candidate.1 == cur.1 && candidate.2 < cur.2)
                    || (candidate.0 == cur.0
                        && candidate.1 == cur.1
                        && candidate.2 == cur.2
                        && candidate.3 < cur.3)
            }
        };
        if better {
            best = Some(candidate);
        }
    }
    best.map(|(_, _, _, _, f)| f)
        .unwrap_or(RedirectFormat::Default)
}

/// 对应 Express `res.redirect(status, url)`：Location 经 encodeUrl；按 Accept 返回文本 / HTML / 空 body。
fn redirect_response(
    status: u16,
    url: &str,
    accept: Option<&str>,
    head_only: bool,
    no_cookie: bool,
    cookies: &[String],
) -> Response {
    let status_code = StatusCode::from_u16(status).unwrap_or(StatusCode::FOUND);
    let phrase = status_code.canonical_reason().unwrap_or("Found");
    let encoded = encode_url(url);
    let (content_type, body) = match redirect_format(accept) {
        RedirectFormat::Text => (
            Some("text/plain; charset=utf-8"),
            format!("{phrase}. Redirecting to {encoded}"),
        ),
        RedirectFormat::Html => (
            Some("text/html; charset=utf-8"),
            format!(
                "<!DOCTYPE html><head><title>{phrase}</title></head><body><p>{phrase}. Redirecting to {}</p></body>",
                escape_html(&encoded)
            ),
        ),
        RedirectFormat::Default => (None, String::new()),
    };
    let content_len = body.len();
    let mut res = Response::new(Body::from(if head_only { String::new() } else { body }));
    *res.status_mut() = status_code;
    res.headers_mut()
        .insert(header::VARY, HeaderValue::from_static("Accept"));
    if let Some(ct) = content_type {
        res.headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_static(ct));
    }
    if let Ok(v) = HeaderValue::from_str(&content_len.to_string()) {
        res.headers_mut().insert(header::CONTENT_LENGTH, v);
    }
    if let Ok(v) = HeaderValue::from_str(&encoded) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    if !no_cookie {
        for c in cookies {
            if let Ok(v) = HeaderValue::from_str(c) {
                res.headers_mut().append(header::SET_COOKIE, v);
            }
        }
    }
    res
}

/// Express `finalhandler` 的默认 HTML 错误页（未知路由 / body 超限）。
fn finalhandler_response(head_only: bool, status: u16, message: &str) -> Response {
    let body = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Error</title>\n</head>\n<body>\n<pre>{}</pre>\n</body>\n</html>\n",
        escape_html(message)
    );
    let mut res = Response::new(if head_only {
        Body::empty()
    } else {
        Body::from(body)
    });
    *res.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::NOT_FOUND);
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    res.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'"),
    );
    res.headers_mut().insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    res
}

fn json_response(status: u16, body: &Value, cookies: &[String]) -> Response {
    // Express 的 `res.send(string)` 会原样输出字符串（不额外包 JSON 引号）；
    // 空字符串即空响应体。对象/数组/数字等仍走 JSON 序列化。
    let (bytes, content_type) = match body {
        Value::String(s) if s.is_empty() => (String::new(), "application/json; charset=utf-8"),
        // 上游统一设置了 JSON Content-Type，res.send(string) 也保留 application/json
        Value::String(s) => (s.clone(), "application/json; charset=utf-8"),
        other => (other.to_string(), "application/json; charset=utf-8"),
    };
    let mut res = Response::new(Body::from(bytes));
    *res.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    res.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    for c in cookies {
        if let Ok(v) = HeaderValue::from_str(c) {
            res.headers_mut().append(header::SET_COOKIE, v);
        }
    }
    res
}

fn parse_multipart(
    body: &[u8],
    boundary: &str,
) -> (
    Vec<(String, String)>,
    indexmap::IndexMap<String, crate::util::index::UploadFile>,
) {
    let mut fields = Vec::new();
    let mut files = indexmap::IndexMap::new();
    let delim = format!("--{boundary}").into_bytes();
    let mut pos = 0usize;
    while let Some(found) = find_bytes(&body[pos..], &delim) {
        let mut p = pos + found + delim.len();
        if body.get(p..p + 2) == Some(b"--") {
            break;
        }
        if body.get(p..p + 2) == Some(b"\r\n") {
            p += 2;
        }
        let Some(header_rel) = find_bytes(&body[p..], b"\r\n\r\n") else {
            break;
        };
        let header_end = p + header_rel;
        let headers = String::from_utf8_lossy(&body[p..header_end]).into_owned();
        let data_start = header_end + 4;
        let next = find_bytes(&body[data_start..], &delim)
            .map(|rel| data_start + rel)
            .unwrap_or(body.len());
        let mut data_end = next;
        if data_end >= data_start + 2 && body.get(data_end - 2..data_end) == Some(b"\r\n") {
            data_end -= 2;
        }
        let data = &body[data_start..data_end];
        let mut name = String::new();
        let mut filename: Option<String> = None;
        let mut mimetype = "application/octet-stream".to_string();
        for line in headers.split("\r\n") {
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("content-disposition:") {
                for part in line.split(';').skip(1) {
                    let part = part.trim();
                    if let Some(v) = part.strip_prefix("name=") {
                        name = v.trim_matches('"').to_string();
                    } else if let Some(v) = part.strip_prefix("filename=") {
                        filename = Some(v.trim_matches('"').to_string());
                    }
                }
            } else if lower.starts_with("content-type:") {
                if let Some((_, v)) = line.split_once(':') {
                    mimetype = v.trim().to_string();
                }
            }
        }
        if !name.is_empty() {
            if let Some(fname) = filename {
                let md5 = crate::util::crypto::md5_hex(data);
                files.insert(
                    name,
                    crate::util::index::UploadFile {
                        name: fname,
                        mimetype,
                        data: data.to_vec(),
                        size: data.len(),
                        md5,
                    },
                );
            } else {
                fields.push((name, String::from_utf8_lossy(data).into_owned()));
            }
        }
        pos = next;
        if pos <= data_start || pos >= body.len() {
            break;
        }
    }
    (fields, files)
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn parse_pairs(s: &str) -> Vec<(String, String)> {
    serde_urlencoded::from_str::<Vec<(String, String)>>(s).unwrap_or_default()
}

fn request_cookies(req: &HttpRequest) -> Cookie {
    let mut c = Cookie::new();
    for h in req.headers().get_all(header::COOKIE) {
        if let Ok(s) = h.to_str() {
            // 与上游 server.js 的 Cookie Parser 保持一致：
            // crack < 1 或 crack == pair.length - 1 的片段直接忽略，解码后再 trim。
            for pair in s.split(';') {
                let Some(crack) = pair.find('=') else {
                    continue;
                };
                if crack < 1 || crack == pair.len() - 1 {
                    continue;
                }
                let key = decode_uri_component(&pair[..crack]).trim().to_string();
                let value = decode_uri_component(&pair[crack + 1..]).trim().to_string();
                c.insert(key, value);
            }
        }
    }
    c
}

/// 对应上游对 `req.body.cookie` / `req.query.cookie` 的处理：
/// 字符串先 `decodeURIComponent` 再 `cookieToJson`，JSON 对象/数组保留原生键值。
fn cookie_from_js_value(v: &Value) -> Option<Cookie> {
    let mut cookie = Cookie::new();
    match v {
        Value::String(s) => {
            cookie = cookie_to_json(&decode_uri_component(s));
        }
        Value::Object(m) => {
            for (k, val) in m {
                cookie.insert(k.clone(), js_string(val));
            }
        }
        Value::Array(a) => {
            for (i, val) in a.iter().enumerate() {
                cookie.insert(i.to_string(), js_string(val));
            }
        }
        _ => {}
    }
    // 对应 hasCookie：非空对象（字符串已转成对象）才算有 cookie
    (!cookie.is_empty()).then_some(cookie)
}

fn file_cookie(
    files: &indexmap::IndexMap<String, crate::util::index::UploadFile>,
) -> Option<Cookie> {
    // 对应上游 `req.files.cookie`：express-fileupload 文件对象的可枚举键是
    // name/data/size/encoding/tempFilePath/truncated/mimetype/md5/mv。
    // 这里对齐其中的静态元数据键；tempFilePath 和 mv 函数属于运行时字段，不包含。
    let f = files.get("cookie")?;
    let mut c = Cookie::new();
    c.insert("name".into(), f.name.clone());
    c.insert("data".into(), String::from_utf8_lossy(&f.data).into_owned());
    c.insert("size".into(), f.size.to_string());
    c.insert("encoding".into(), "7bit".into());
    c.insert("truncated".into(), "false".into());
    c.insert("mimetype".into(), f.mimetype.clone());
    c.insert("md5".into(), f.md5.clone());
    Some(c)
}

fn resolve_cookie(
    files: &indexmap::IndexMap<String, crate::util::index::UploadFile>,
    body_cookie: Option<&Value>,
    query_cookie: Option<&Value>,
    header_cookie: Cookie,
) -> Cookie {
    file_cookie(files)
        .or_else(|| body_cookie.and_then(cookie_from_js_value))
        .or_else(|| query_cookie.and_then(cookie_from_js_value))
        .unwrap_or(header_cookie)
}

async fn handle(State(app): State<Arc<App>>, req: HttpRequest) -> Response {
    if req.method() == Method::OPTIONS {
        return Response::builder().status(204).body(Body::empty()).unwrap();
    }
    let path = {
        let p = req.uri().path();
        if p.len() > 1 {
            p.trim_end_matches('/').to_string()
        } else {
            p.to_string()
        }
    };
    if path == "/" {
        return json_response(200, &json!({ "code": 200, "msg": "neteasy-backend" }), &[]);
    }
    let Some(module) = app
        .routes
        .get(&path)
        .or_else(|| app.routes_ci.get(&path.to_lowercase()))
        .copied()
    else {
        // finalhandler 的 getResourceName 取 original url 的 pathname（不含 query），再经 encodeUrl。
        let resource = req.uri().path();
        let message = format!("Cannot {} {}", req.method(), encode_url(resource));
        return finalhandler_response(req.method() == Method::HEAD, 404, &message);
    };

    let method = req.method().clone();
    let accept_header = req
        .headers()
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let ip = req
        .extensions()
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .map(|c| c.0.ip().to_string())
        .unwrap_or_default();
    let cookies_from_header = request_cookies(&req);
    let query_str = req.uri().query().unwrap_or("").to_string();
    let is_form = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.starts_with("application/x-www-form-urlencoded"))
        .unwrap_or(false);
    let is_json = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.starts_with("application/json"))
        .unwrap_or(false);
    let content_type = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let boundary = content_type
        .split(';')
        .find_map(|p| p.trim().strip_prefix("boundary="))
        .map(|b| b.trim_matches('"').to_string());
    let is_multipart = content_type.starts_with("multipart/form-data") && boundary.is_some();
    let max_body = if is_multipart {
        512 * 1024 * 1024
    } else {
        500 * 1024 * 1024
    };
    let bytes = match to_bytes(req.into_body(), max_body).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return finalhandler_response(method == Method::HEAD, 413, "Payload Too Large");
        }
    };
    let body_text = if is_multipart {
        String::new()
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };

    // 对应上游的 Object.assign({}, req.query, req.body, { cookie })
    let mut params = indexmap::IndexMap::<String, String>::new();
    let mut headers_obj = indexmap::IndexMap::<String, String>::new();
    let mut raw_body = indexmap::IndexMap::<String, Value>::new();
    let mut files = indexmap::IndexMap::<String, crate::util::index::UploadFile>::new();
    let mut query_cookie_items: Vec<Value> = Vec::new();
    for (k, v) in parse_pairs(&query_str) {
        if k == "cookie" {
            query_cookie_items.push(Value::String(v.clone()));
        }
        params.insert(k, v);
    }
    // Express 5 的 query parser 遇到重复键会得到数组；单值才是字符串。
    let query_cookie_value: Option<Value> = match query_cookie_items.len() {
        0 => None,
        1 => query_cookie_items.into_iter().next(),
        _ => Some(Value::Array(query_cookie_items)),
    };
    let mut body_cookie_value: Option<Value> = None;
    if is_multipart {
        if let Some(b) = boundary.as_deref() {
            let (fields, parsed_files) = parse_multipart(&bytes, b);
            for (k, v) in fields {
                if k == "cookie" {
                    body_cookie_value = Some(Value::String(v.clone()));
                }
                params.insert(k, v);
            }
            files = parsed_files;
        }
    } else if is_form {
        for (k, v) in parse_pairs(&body_text) {
            if k == "cookie" {
                body_cookie_value = Some(Value::String(v.clone()));
            }
            params.insert(k, v);
        }
    } else if is_json {
        // express.json() 默认 strict：只接受对象/数组；语法错误或顶层原始值由
        // Express 默认错误处理器返回 400 HTML 页。
        if !body_text.trim().is_empty() {
            let parsed = match serde_json::from_str::<Value>(&body_text) {
                Ok(v @ Value::Object(_)) | Ok(v @ Value::Array(_)) => Ok(v),
                Ok(_) => Err("Unexpected token in JSON".to_string()),
                Err(e) => Err(e.to_string()),
            };
            let mut parsed_body = match parsed {
                Ok(v) => v,
                Err(msg) => {
                    return finalhandler_response(
                        method == Method::HEAD,
                        400,
                        &format!("SyntaxError: {msg}"),
                    );
                }
            };
            crate::util::index::js_normalize_json(&mut parsed_body);
            let mut entries: Vec<(String, Value)> = Vec::new();
            match parsed_body {
                Value::Object(m) => entries.extend(m),
                Value::Array(items) => {
                    for (i, v) in items.into_iter().enumerate() {
                        entries.push((i.to_string(), v));
                    }
                }
                _ => {}
            }
            for (k, v) in entries {
                raw_body.insert(k.clone(), v.clone());
                if k == "cookie" {
                    body_cookie_value = Some(v.clone());
                }
                if k == "headers" {
                    if let Value::Object(hm) = &v {
                        for (hk, hv) in hm {
                            let joined = match hv {
                                Value::String(s) => Some(s.clone()),
                                Value::Array(items) => Some(
                                    items
                                        .iter()
                                        .map(|x| {
                                            if x.is_null() {
                                                String::new()
                                            } else {
                                                js_string(x)
                                            }
                                        })
                                        .collect::<Vec<_>>()
                                        .join(if hk.eq_ignore_ascii_case("cookie") {
                                            "; "
                                        } else {
                                            ", "
                                        }),
                                ),
                                Value::Number(_) | Value::Bool(_) => Some(js_string(hv)),
                                _ => None,
                            };
                            if let Some(val) = joined {
                                headers_obj.insert(hk.clone(), val);
                            }
                        }
                    }
                }
                params.insert(k, js_string(&v));
            }
        }
    }
    // 对应上游优先级：fileCookie > bodyCookie > queryCookie > req.cookies
    // （空字符串/空对象都视为无效，继续回退下一级）
    params.shift_remove("cookie");
    let cookie = resolve_cookie(
        &files,
        body_cookie_value.as_ref(),
        query_cookie_value.as_ref(),
        cookies_from_header,
    );
    let no_cookie = match raw_body.get("noCookie") {
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) if n.as_f64() == Some(0.0) => false,
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
        None => params.get("noCookie").is_some_and(|s| !s.is_empty()),
    };
    let query = Query {
        params,
        files,
        cookie,
        headers: headers_obj,
        raw_body,
        ip,
    };

    // 只缓存白名单里的 GET 请求
    let cache_key = (method == Method::GET && app.cache.cacheable(&path))
        .then(|| ResponseCache::key(&path, &query));
    if let Some(hit) = cache_key.as_deref().and_then(|k| app.cache.get(k)) {
        let mut res = json_response(hit.status, &hit.body, &[]);
        res.headers_mut()
            .insert("x-neteasy-cache", HeaderValue::from_static("hit"));
        return res;
    }

    match module(query, &app.request).await {
        Ok(answer) => {
            // 对应上游 server.js 的 `if (moduleResponse.redirectUrl) res.redirect(status, url)`
            //（目前只有 /song/url/v1/302 使用）。
            if let Some(url) = &answer.redirect_url {
                return redirect_response(
                    answer.status,
                    url,
                    accept_header.as_deref(),
                    method == Method::HEAD,
                    no_cookie,
                    &answer.cookie,
                );
            }
            if let Some(key) = cache_key {
                app.cache.put(key, &answer);
            }
            let cookies: &[String] = if no_cookie { &[] } else { &answer.cookie };
            json_response(answer.status, &answer.body, cookies)
        }
        Err(answer) => error_response(answer, no_cookie),
    }
}

fn error_response(answer: Answer, no_cookie: bool) -> Response {
    // 对应 server.js 的 `if (!body)`：只有 JS falsy 值才是空响应，空对象 {} 是合法的。
    let empty = match &answer.body {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64().map(|v| v == 0.0).unwrap_or(false),
        Value::String(s) => s.is_empty(),
        _ => false,
    };
    if empty {
        return json_response(
            404,
            &json!({ "code": 404, "data": null, "msg": "Not Found" }),
            &[],
        );
    }
    let mut body = answer.body.clone();
    // 上游是 `body.code == '301'` 松等于（数字 301 或字符串 "301" 都命中）
    let is_301 = match body.get("code") {
        Some(Value::Number(n)) => n.as_f64() == Some(301.0),
        Some(Value::String(s)) => s.trim() == "301",
        _ => false,
    };
    if is_301 {
        body["msg"] = json!("需要登录");
    }
    let cookies: &[String] = if no_cookie { &[] } else { &answer.cookie };
    json_response(answer.status, &body, cookies)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower::ServiceExt;

    fn app() -> Router {
        let dir = std::env::temp_dir().join(format!("neteasy-srv-{}", rand::random::<u32>()));
        build_app(Request::new(dir))
    }

    async fn get(path: &str) -> (u16, Value) {
        let res = app()
            .oneshot(
                axum::http::Request::builder()
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = res.status().as_u16();
        let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn routes_are_case_insensitive_like_express() {
        // 路由存在时（即便后面联网失败）不应该是路由层的 404 "Not Found"
        let (_, b) = get("/Login/QR/create?key=k").await;
        assert_eq!(b["data"]["qrurl"], "https://music.163.com/login?codekey=k");
    }

    #[tokio::test]
    async fn unknown_route_is_404_html_like_express() {
        let res = app()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/nope?x=1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status().as_u16(), 404);
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(text.contains("<pre>Cannot GET /nope</pre>"), "{text}");
        assert!(!text.contains("Cannot GET /nope?x=1"), "{text}");
    }

    #[tokio::test]
    async fn malformed_json_body_returns_400_html() {
        let res = app()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/login/status")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{\"a\":"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status().as_u16(), 400);
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        let bytes = to_bytes(res.into_body(), 1 << 20).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(text.contains("SyntaxError:"), "{text}");
    }

    #[tokio::test]
    async fn redirect_matches_express_format_and_encode_url() {
        let url = "https://e.com/a b中文?x=1&y=%E4%B8%AD%zz";
        let encoded = "https://e.com/a%20b%E4%B8%AD%E6%96%87?x=1&y=%E4%B8%AD%25zz";
        assert_eq!(
            encode_url("https://e.com/a[b]^\\|{}`\"<>"),
            "https://e.com/a[b]^\\|%7B%7D%60%22%3C%3E"
        );

        // 无 Accept：text/plain
        assert_eq!(redirect_format(None), RedirectFormat::Text);
        assert_eq!(
            redirect_format(Some("application/json")),
            RedirectFormat::Default
        );
        assert_eq!(redirect_format(Some("text/html")), RedirectFormat::Html);
        assert_eq!(
            redirect_format(Some("text/plain;q=0, */*")),
            RedirectFormat::Html
        );
        assert_eq!(
            redirect_format(Some("text/*;q=0, */*")),
            RedirectFormat::Default
        );
        assert_eq!(
            redirect_format(Some("text/html;q=0.5, text/*;q=0.5")),
            RedirectFormat::Html
        );
        assert_eq!(
            redirect_format(Some("text/*;q=0.8, text/html;q=0.8, text/plain;q=0.8")),
            RedirectFormat::Html
        );
        assert_eq!(
            redirect_format(Some("text/*;q=0.8, text/plain;q=0.8, text/html;q=0.8")),
            RedirectFormat::Text
        );
        assert_eq!(redirect_format(Some("*/*;q=0")), RedirectFormat::Default);

        let res = redirect_response(302, url, None, false, false, &[]);
        assert_eq!(res.status().as_u16(), 302);
        assert_eq!(res.headers().get(header::LOCATION).unwrap(), encoded);
        assert_eq!(res.headers().get(header::VARY).unwrap(), "Accept");
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/plain; charset=utf-8"
        );
        let text =
            String::from_utf8(to_bytes(res.into_body(), 1 << 20).await.unwrap().to_vec()).unwrap();
        assert_eq!(text, format!("Found. Redirecting to {encoded}"));

        // Accept: application/json → 空 body，不设置 Content-Type
        let res = redirect_response(302, url, Some("application/json"), false, false, &[]);
        assert_eq!(res.headers().get(header::CONTENT_TYPE), None);
        assert_eq!(res.headers().get(header::CONTENT_LENGTH).unwrap(), "0");
        assert!(to_bytes(res.into_body(), 1 << 20).await.unwrap().is_empty());

        // Accept: text/html → Express 5 完整 HTML 片段，且 HTML 转义
        let res = redirect_response(302, url, Some("text/html"), false, false, &[]);
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        let html =
            String::from_utf8(to_bytes(res.into_body(), 1 << 20).await.unwrap().to_vec()).unwrap();
        assert_eq!(
            html,
            format!(
                "<!DOCTYPE html><head><title>Found</title></head><body><p>Found. Redirecting to {}</p></body>",
                encoded.replace('&', "&amp;")
            )
        );

        // HEAD：保留 Content-Length，body 为空
        let res = redirect_response(302, url, Some("text/html"), true, false, &[]);
        assert_eq!(res.headers().get(header::CONTENT_LENGTH).unwrap(), "152");
        assert!(to_bytes(res.into_body(), 1 << 20).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn qr_create_returns_url_and_png_without_network() {
        let (s, b) = get("/login/qr/create?key=abc123&qrimg=true").await;
        assert_eq!(s, 200);
        assert_eq!(
            b["data"]["qrurl"],
            "https://music.163.com/login?codekey=abc123"
        );
        assert!(b["data"]["qrimg"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,"));
    }

    #[tokio::test]
    async fn qr_create_without_qrimg_has_empty_image() {
        let (_, b) = get("/login/qr/create?key=k").await;
        assert_eq!(b["data"]["qrimg"], "");
    }

    fn q(params: &[(&str, &str)], music_u: Option<&str>) -> Query {
        let mut query = Query::default();
        for (k, v) in params {
            query.params.insert(k.to_string(), v.to_string());
        }
        if let Some(u) = music_u {
            query.cookie.insert("MUSIC_U".into(), u.into());
        }
        query
    }

    fn ok_answer() -> Answer {
        Answer::new(200, json!({ "code": 200, "data": [1, 2, 3] }), vec![])
    }

    #[test]
    fn cache_key_separates_accounts_params_and_cache_busting() {
        let guest = ResponseCache::key("/search", &q(&[("keywords", "a")], None));
        let user = ResponseCache::key("/search", &q(&[("keywords", "a")], Some("tok")));
        assert_ne!(guest, user, "游客和登录用户不能共用缓存");
        assert_ne!(
            user,
            ResponseCache::key("/search", &q(&[("keywords", "b")], Some("tok")))
        );
        // 参数顺序无关
        assert_eq!(
            ResponseCache::key("/x", &q(&[("a", "1"), ("b", "2")], None)),
            ResponseCache::key("/x", &q(&[("b", "2"), ("a", "1")], None))
        );
        // 带 timestamp 就等于换了一个键，相当于绕过缓存
        assert_ne!(
            ResponseCache::key("/banner", &q(&[("type", "1")], None)),
            ResponseCache::key("/banner", &q(&[("type", "1"), ("timestamp", "1")], None))
        );
    }

    #[test]
    fn only_read_mostly_routes_are_cacheable() {
        let c = ResponseCache::new(DEFAULT_CACHE_TTL);
        for p in [
            "/banner",
            "/search",
            "/song/detail",
            "/lyric/new",
            "/comment/new",
        ] {
            assert!(c.cacheable(p), "{p}");
        }
        for p in [
            "/login/status",
            "/login/qr/check",
            "/like",
            "/likelist",
            "/comment/like",
            "/song/url/v1",
            "/register/anonimous",
        ] {
            assert!(!c.cacheable(p), "{p} 不应缓存");
        }
        for p in [
            "/artist/detail",
            "/artist/sub",
            "/playlist/tracks",
            "/comment/music",
            "/mv/url",
            "/song/download/url/v1",
        ] {
            assert!(!c.cacheable(p), "{p} 不应缓存");
        }
        for p in ["/song/red/count", "/simi/song", "/song/wiki/summary"] {
            assert!(c.cacheable(p), "{p}");
        }
        assert!(
            !ResponseCache::new(Duration::ZERO).cacheable("/banner"),
            "ttl=0 即关闭"
        );
    }

    #[test]
    fn cache_hit_expiry_and_rejection_rules() {
        let c = ResponseCache::new(Duration::from_millis(80));
        c.put("k".into(), &ok_answer());
        assert_eq!(c.get("k").unwrap().body["data"], json!([1, 2, 3]));
        std::thread::sleep(Duration::from_millis(120));
        assert!(c.get("k").is_none(), "过期后应当失效");

        c.put(
            "with-cookie".into(),
            &Answer::new(200, json!({ "code": 200 }), vec!["MUSIC_U=x".into()]),
        );
        c.put(
            "biz-error".into(),
            &Answer::new(200, json!({ "code": 801 }), vec![]),
        );
        c.put(
            "http-error".into(),
            &Answer::new(400, json!({ "code": 200 }), vec![]),
        );
        for k in ["with-cookie", "biz-error", "http-error"] {
            assert!(c.get(k).is_none(), "{k} 不应被缓存");
        }
    }

    #[test]
    fn cache_is_bounded() {
        let c = ResponseCache::new(DEFAULT_CACHE_TTL);
        for i in 0..(CACHE_MAX_ENTRIES + 20) {
            c.put(format!("k{i}"), &ok_answer());
        }
        assert!(c.entries.lock().unwrap().len() <= CACHE_MAX_ENTRIES);
        assert!(
            c.get(&format!("k{}", CACHE_MAX_ENTRIES + 19)).is_some(),
            "最新的应当还在"
        );
    }

    #[test]
    fn json_body_cookie_object_is_preserved() {
        let body = json!({ "cookie": { "MUSIC_U": "tok123", "n": 1, "b": false, "z": null } });
        let cookie = resolve_cookie(
            &Default::default(),
            Some(&body["cookie"]),
            None,
            Cookie::new(),
        );
        assert_eq!(cookie.get("MUSIC_U").unwrap(), "tok123");
        assert_eq!(cookie.get("n").unwrap(), "1");
        assert_eq!(cookie.get("b").unwrap(), "false");
        assert_eq!(cookie.get("z").unwrap(), "null");
    }

    #[test]
    fn empty_body_cookie_falls_back_to_query_cookie() {
        let body = Value::String(String::new());
        let query = Value::String("MUSIC_U%3Dqok".into());
        let mut header = Cookie::new();
        header.insert("MUSIC_U".into(), "hdr".into());
        let cookie = resolve_cookie(&Default::default(), Some(&body), Some(&query), header);
        assert_eq!(cookie.get("MUSIC_U").unwrap(), "qok");

        // body 里真实的 cookie 优先于 query
        let body = Value::String("MUSIC_U%3Dbody".into());
        let cookie = resolve_cookie(
            &Default::default(),
            Some(&body),
            Some(&Value::String("MUSIC_U%3Dqok".into())),
            Cookie::new(),
        );
        assert_eq!(cookie.get("MUSIC_U").unwrap(), "body");

        // 空对象/空字符串都继续回退
        let cookie = resolve_cookie(
            &Default::default(),
            Some(&json!({})),
            Some(&Value::String(String::new())),
            Cookie::new(),
        );
        assert!(cookie.is_empty());
    }

    #[test]
    fn duplicate_query_cookie_becomes_numeric_keys_like_array_object() {
        let query = json!(["MUSIC_U=first", "second"]);
        let cookie = resolve_cookie(&Default::default(), None, Some(&query), Cookie::new());
        assert_eq!(cookie.get("0").unwrap(), "MUSIC_U=first");
        assert_eq!(cookie.get("1").unwrap(), "second");
        assert_eq!(cookie.len(), 2);
    }

    #[test]
    fn uploaded_cookie_file_has_highest_priority() {
        let mut files = indexmap::IndexMap::new();
        files.insert(
            "cookie".to_string(),
            crate::util::index::UploadFile {
                name: "x.txt".into(),
                mimetype: "text/plain".into(),
                data: b"abc".to_vec(),
                size: 3,
                md5: crate::util::crypto::md5_hex(b"abc"),
            },
        );
        let cookie = resolve_cookie(
            &files,
            Some(&json!({"MUSIC_U": "body"})),
            Some(&json!("MUSIC_U=query")),
            Cookie::new(),
        );
        assert_eq!(cookie.get("name").unwrap(), "x.txt");
        assert_eq!(cookie.get("data").unwrap(), "abc");
        assert_eq!(cookie.get("size").unwrap(), "3");
        assert_eq!(cookie.get("encoding").unwrap(), "7bit");
        assert_eq!(cookie.get("truncated").unwrap(), "false");
        assert_eq!(cookie.get("mimetype").unwrap(), "text/plain");
        assert_eq!(
            cookie.get("md5").unwrap(),
            &crate::util::crypto::md5_hex(b"abc")
        );
        assert!(!cookie.contains_key("fieldname"));
        assert!(!cookie.contains_key("originalname"));
        assert!(!cookie.contains_key("MUSIC_U"));
    }

    #[test]
    fn cookie_header_parser_matches_express_cookie_parser() {
        let req = axum::http::Request::builder()
            .header(header::COOKIE, "MUSIC_U=a%20b==; empty=;=bad; x=%E4%B8%AD ")
            .body(Body::empty())
            .unwrap();
        let cookie = request_cookies(&req);
        assert_eq!(cookie.get("MUSIC_U").unwrap(), "a b==");
        assert_eq!(cookie.get("x").unwrap(), "中");
        assert!(!cookie.contains_key("empty"));
        assert!(!cookie.contains_key(""));
    }

    #[test]
    fn registry_routes_match_upstream_naming() {
        let routes: Vec<String> = registry().into_iter().map(|(_, r, _)| r).collect();
        for r in [
            "/song/url/v1",
            "/login/qr/check",
            "/playlist/track/all",
            "/lyric/new",
            "/search/suggest",
            "/register/anonimous",
        ] {
            assert!(routes.contains(&r.to_string()), "missing {r}");
        }
    }
}
