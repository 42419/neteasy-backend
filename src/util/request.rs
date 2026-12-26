//! 对应 NeteaseCloudMusicApi 的 `util/request.js`：按加密方式构造加密请求、发送，
//! 并把响应解密、规整成 [`Answer`]。
//!
//! 支持的加密方式：`weapi`、`eapi`、`api`、`xeapi`（neteasy 应用用到的）。
//! `linuxapi` 加密与出站代理未移植；neapi、checkToken（反作弊）、unblock 已按上游实现。

use super::config::*;
use super::crypto::{self, XeapiOptions, XeapiPublicKey};
use super::index::*;
use super::option::Options;
use indexmap::IndexMap;
use rand::RngCore;
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::watch;

/// 上游的模块返回约定：`{ status, body, cookie, redirectUrl? }`。
#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u16,
    pub body: Value,
    pub cookie: Vec<String>,
    pub redirect_url: Option<String>,
}

impl Answer {
    pub fn new(status: u16, body: Value, cookie: Vec<String>) -> Self {
        Answer {
            status,
            body,
            cookie,
            redirect_url: None,
        }
    }
    pub fn error(status: u16, msg: impl Into<String>) -> Self {
        Answer::new(status, json!({ "code": status, "msg": msg.into() }), vec![])
    }
}

pub type AnswerResult = Result<Answer, Answer>;

const SPECIAL_STATUS_CODES: [i64; 8] = [201, 302, 400, 502, 800, 801, 802, 803];

const UA_WEAPI_PC: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36 Edg/124.0.0.0";
const UA_API_ANDROID: &str = "NeteaseMusic/9.5.61.260802021928(9005061);Dalvik/2.1.0 (Linux; U; Android 12; HBN-AL00 Build/cd737a2.0)";
const UA_API_IPHONE: &str = "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)";
const UA_OSX: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

struct OsInfo {
    os: &'static str,
    appver: &'static str,
    osver: &'static str,
    channel: &'static str,
}

fn os_map(name: &str) -> OsInfo {
    match name {
        "linux" => OsInfo {
            os: "linux",
            appver: "1.2.1.0428",
            osver: "Deepin 20.9",
            channel: "netease",
        },
        "android" => OsInfo {
            os: "android",
            appver: "8.20.20.231215173437",
            osver: "14",
            channel: "xiaomi",
        },
        "iphone" => OsInfo {
            os: "iPhone OS",
            appver: "9.0.90",
            osver: "16.2",
            channel: "distribution",
        },
        "osx" => OsInfo {
            os: "osx",
            appver: "3.1.10.5100",
            osver: "15.5",
            channel: "netease",
        },
        _ => OsInfo {
            os: "pc",
            appver: "3.1.17.204416",
            osver: "Microsoft-Windows-10-Professional-build-19045-64bit",
            channel: "netease",
        },
    }
}

/// 可变的运行时状态（上游把这些放在模块级变量和临时目录文件里）。
#[derive(Default)]
struct State {
    device_id: String,
    anonymous_token: String,
    xeapi_key: Option<XeapiPublicKey>,
    xeapi_session_id: String,
    xeapi_session_key: String,
    nmtid: String,
    nmtid_retries_left: u8,
    wnmcid: String,
    /// 对应上游的 `global.cnIp`：启动时生成一次，整个运行期复用，避免同一会话里 IP 来回变
    cn_ip: String,
    /// 对应上游的全局 `neapiUserStatus`（响应头 X-USER-STATUS）
    neapi_user_status: String,
}

struct Inner {
    http: reqwest::Client,
    data_dir: PathBuf,
    state: RwLock<State>,
    ready: watch::Sender<bool>,
    /// 服务器级默认：是否一律用随机中国 IP 填充 X-Real-IP（单次请求可用 `randomCNIP` 覆盖）
    random_cn_ip_default: AtomicBool,
    neapi_refreshing: AtomicBool,
}

/// 请求管线的共享句柄，克隆开销很小。
#[derive(Clone)]
pub struct Request {
    inner: Arc<Inner>,
    wait_ready: bool,
}

/// 构造完成、待发送的请求（与发送分开，便于单元测试）。
#[derive(Debug)]
pub struct Prepared {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub crypto: String,
    pub use_e_r: bool,
    pub use_xeapi: bool,
    pub use_neapi: bool,
    /// 是否需要探测 NMTID（eapi 且还没有 NMTID）
    pub nmtid_probe: bool,
}

fn random_hex(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}

fn clean_set_cookie(c: &str) -> String {
    // 上游写法：x.replace(/\s*Domain=[^(;|$)]+;*/, '')（去掉 Set-Cookie 里的 Domain 属性）
    let parts: Vec<&str> = c
        .split(';')
        .map(|p| p.trim())
        .filter(|p| !p.is_empty() && !p.starts_with("Domain="))
        .collect();
    parts.join("; ")
}

impl Request {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        let data_dir = data_dir.into();
        let _ = std::fs::create_dir_all(&data_dir);
        let read = |name: &str| {
            std::fs::read_to_string(data_dir.join(name))
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        let xeapi_key = serde_json::from_str::<Value>(&read("xeapi_public_key"))
            .ok()
            .and_then(|v| {
                Some(XeapiPublicKey {
                    public_key_b64: v.get("publicKey")?.as_str()?.to_string(),
                    version: v.get("version").map(js_string).unwrap_or_default(),
                    sk: v.get("sk")?.as_str()?.to_string(),
                })
            });
        let device_id = read("device_id");
        let anonymous_token = read("anonymous_token");
        let cached = xeapi_key.is_some() && !device_id.is_empty() && !anonymous_token.is_empty();
        let wnmcid = {
            let letters: String = (0..6)
                .map(|_| (b'a' + (rand::random::<u8>() % 26)) as char)
                .collect();
            format!("{}.{}.01.0", letters, now_ms())
        };
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            // 并发请求（比如首页同时拉 4 个接口）复用连接、减少握手；小包请求不等 Nagle 合并
            .tcp_nodelay(true)
            .pool_idle_timeout(Duration::from_secs(90))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("http client");
        let (ready, _) = watch::channel(cached);
        Request {
            inner: Arc::new(Inner {
                http,
                data_dir,
                state: RwLock::new(State {
                    device_id,
                    anonymous_token,
                    xeapi_key,
                    nmtid_retries_left: 3,
                    wnmcid,
                    cn_ip: generate_random_chinese_ip(),
                    ..Default::default()
                }),
                ready,
                random_cn_ip_default: AtomicBool::new(false),
                neapi_refreshing: AtomicBool::new(false),
            }),
            wait_ready: true,
        }
    }

    /// 引导流程自己使用的句柄（不能等待引导完成，否则会死锁）。
    pub fn for_bootstrap(&self) -> Request {
        Request {
            inner: self.inner.clone(),
            wait_ready: false,
        }
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.inner.http
    }

    pub fn data_dir(&self) -> &std::path::Path {
        &self.inner.data_dir
    }

    pub fn device_id(&self) -> String {
        self.inner.state.read().unwrap().device_id.clone()
    }

    pub fn set_device_id(&self, id: &str) {
        self.inner.state.write().unwrap().device_id = id.to_string();
        self.persist("device_id", id);
    }

    pub fn anonymous_token(&self) -> String {
        self.inner.state.read().unwrap().anonymous_token.clone()
    }

    pub fn set_anonymous_token(&self, token: &str) {
        self.inner.state.write().unwrap().anonymous_token = token.to_string();
        self.persist("anonymous_token", token);
    }

    pub fn xeapi_public_key(&self) -> Option<XeapiPublicKey> {
        self.inner.state.read().unwrap().xeapi_key.clone()
    }

    pub fn set_xeapi_public_key(&self, key: &XeapiPublicKey, device_id: &str) {
        self.inner.state.write().unwrap().xeapi_key = Some(key.clone());
        let v = json!({ "publicKey": key.public_key_b64, "version": key.version, "sk": key.sk, "deviceId": device_id });
        self.persist("xeapi_public_key", &v.to_string());
    }

    /// 设置服务器级默认：是否一律使用随机中国 IP（对应上游环境变量 `ENABLE_RANDOM_CN_IP`）
    pub fn set_default_random_cn_ip(&self, on: bool) {
        self.inner.random_cn_ip_default.store(on, Ordering::Relaxed);
    }

    /// 本次运行使用的随机中国 IP（对应上游的 `global.cnIp`）
    pub fn cn_ip(&self) -> String {
        self.inner.state.read().unwrap().cn_ip.clone()
    }

    fn random_cn_ip_enabled(&self, options: &Options) -> bool {
        options
            .random_cn_ip
            .unwrap_or_else(|| self.inner.random_cn_ip_default.load(Ordering::Relaxed))
    }

    pub fn mark_ready(&self) {
        // 用 send_replace：没有订阅者时 `send` 不会更新值
        self.inner.ready.send_replace(true);
    }

    fn persist(&self, name: &str, content: &str) {
        let _ = std::fs::write(self.inner.data_dir.join(name), content);
    }

    async fn wait_until_ready(&self) {
        if !self.wait_ready {
            return;
        }
        let mut rx = self.inner.ready.subscribe();
        if *rx.borrow() {
            return;
        }
        // 首次运行：等待设备 ID、xeapi 公钥和游客 token 就绪，但最多等 20 秒，不会一直挂起
        let _ = tokio::time::timeout(Duration::from_secs(20), rx.wait_for(|v| *v)).await;
    }

    fn process_cookie(&self, cookie: &Cookie, crypto: &str, anticheat: &str) -> Cookie {
        let st = self.inner.state.read().unwrap();
        let nuid = random_hex(32);
        let os = os_map(cookie.get("os").map(|s| s.as_str()).unwrap_or("pc"));
        let mut c = cookie.clone();
        let pick = |c: &Cookie, k: &str, d: String| {
            c.get(k).filter(|v| !v.is_empty()).cloned().unwrap_or(d)
        };
        c.insert("__remember_me".into(), "true".into());
        c.insert("ntes_kaola_ad".into(), "1".into());
        let nuid_v = pick(cookie, "_ntes_nuid", nuid.clone());
        c.insert("_ntes_nuid".into(), nuid_v);
        c.insert(
            "_ntes_nnid".into(),
            pick(cookie, "_ntes_nnid", format!("{},{}", nuid, now_ms())),
        );
        c.insert("WNMCID".into(), pick(cookie, "WNMCID", st.wnmcid.clone()));
        c.insert("WEVNSM".into(), pick(cookie, "WEVNSM", "1.0.0".into()));
        if anticheat == "web" {
            for k in APP_DEVICE_COOKIE_KEYS {
                c.shift_remove(*k);
            }
        } else {
            c.insert("osver".into(), pick(cookie, "osver", os.osver.into()));
            c.insert(
                "deviceId".into(),
                pick(cookie, "deviceId", st.device_id.clone()),
            );
            c.insert("os".into(), pick(cookie, "os", os.os.into()));
            c.insert("channel".into(), pick(cookie, "channel", os.channel.into()));
            c.insert("appver".into(), pick(cookie, "appver", os.appver.into()));
        }
        if let Some(n) = cookie.get("NMTID").filter(|v| !v.is_empty()) {
            c.insert("NMTID".into(), n.clone());
        } else if !st.nmtid.is_empty() {
            c.insert("NMTID".into(), st.nmtid.clone());
        } else if st.nmtid_retries_left == 0 || crypto != "eapi" {
            c.insert("NMTID".into(), format!("00O{}", random_hex(19)));
        }
        if c.get("MUSIC_U").map(|v| v.is_empty()).unwrap_or(true) {
            let cur = c.get("MUSIC_A").filter(|v| !v.is_empty()).cloned();
            c.insert(
                "MUSIC_A".into(),
                cur.unwrap_or_else(|| st.anonymous_token.clone()),
            );
        }
        c
    }

    /// 为 `uri`（如 `/api/song/detail`）构造待发送的请求，对应上游 `createRequest` 里到 `axios(settings)` 之前的部分。
    pub fn prepare(
        &self,
        uri: &str,
        mut data: Map<String, Value>,
        options: &Options,
    ) -> Result<Prepared, Answer> {
        let mut crypto_mode = options.crypto.clone();
        if crypto_mode.is_empty() {
            crypto_mode = if ENCRYPT { "eapi".into() } else { "api".into() };
        }
        // axios 对字符串 body 默认按 form-urlencoded 发送；reqwest 需要显式声明
        let mut headers: Vec<(String, String)> = vec![(
            "Content-Type".into(),
            "application/x-www-form-urlencoded".into(),
        )];
        for (k, v) in &options.headers {
            if !headers.iter().any(|(hk, _)| hk.eq_ignore_ascii_case(k)) {
                headers.push((k.clone(), v.clone()));
            }
        }
        // 上游的取值顺序：显式 realIP > 随机中国 IP（randomCNIP 或服务器默认）> 客户端地址；
        // 客户端地址是本机 IPv6 回环（::1）时同样用随机中国 IP
        let ip = if !options.real_ip.is_empty() {
            options.real_ip.clone()
        } else if self.random_cn_ip_enabled(options) || options.ip == "::1" {
            self.cn_ip()
        } else {
            options.ip.clone()
        };
        if !ip.is_empty() {
            headers.push(("X-Real-IP".into(), ip.clone()));
            headers.push(("X-Forwarded-For".into(), ip));
        }
        let cookie = self.process_cookie(&options.cookie, &crypto_mode, &options.anticheat);
        headers.retain(|(k, _)| !k.eq_ignore_ascii_case("cookie"));
        headers.push(("Cookie".into(), cookie_obj_to_string(&cookie)));
        let csrf = cookie.get("__csrf").cloned().unwrap_or_default();
        let now = now_ms();

        let e_r_opt = options.e_r.clone().or_else(|| data.get("e_r").cloned());
        let e_r = e_r_opt.map(|v| to_boolean(&v)).unwrap_or(ENCRYPT_RESPONSE);
        data.insert("e_r".into(), Value::Bool(e_r));

        let set = |h: &mut Vec<(String, String)>, k: &str, v: String| {
            h.retain(|(n, _)| !n.eq_ignore_ascii_case(k));
            h.push((k.to_string(), v));
        };
        let strip_api = |u: &str| u.get(5..).unwrap_or("").to_string();
        let domain_or = |d: &str| {
            if options.domain.is_empty() {
                d.to_string()
            } else {
                options.domain.clone()
            }
        };
        let ua_or = |d: &str| {
            if options.ua.is_empty() {
                d.to_string()
            } else {
                options.ua.clone()
            }
        };

        let url;
        let mut form: Vec<(String, String)> = Vec::new();
        let mut body_override: Option<String> = None;
        match crypto_mode.as_str() {
            "weapi" => {
                set(&mut headers, "Referer", domain_or(DOMAIN));
                set(&mut headers, "User-Agent", ua_or(UA_WEAPI_PC));
                data.insert("csrf_token".into(), Value::String(csrf));
                let out = crypto::weapi(&Value::Object(data.clone()).to_string());
                form.push(("params".into(), out.params));
                form.push(("encSecKey".into(), out.enc_sec_key));
                url = format!("{}/weapi/{}", domain_or(DOMAIN), strip_api(uri));
            }
            "xeapi" => {
                let pk = self
                    .xeapi_public_key()
                    .ok_or_else(|| Answer::error(500, "xeapi public key is missing"))?;
                let get = |k: &str| cookie.get(k).cloned().unwrap_or_default();
                let is_android = get("os") == "android";
                let xos = "android".to_string();
                let appver = if is_android && !get("appver").is_empty() {
                    get("appver")
                } else {
                    "9.1.65".into()
                };
                let osver = if is_android && !get("osver").is_empty() {
                    get("osver")
                } else {
                    "16".into()
                };
                let buildver = if !get("buildver").is_empty() {
                    get("buildver")
                } else {
                    now.to_string()[..10].to_string()
                };
                let device_id = get("deviceId");
                let sdevice = if !get("sDeviceId").is_empty() {
                    get("sDeviceId")
                } else {
                    device_id.clone()
                };
                set(&mut headers, "User-Agent", ua_or(UA_API_ANDROID));
                set(&mut headers, "X-Client-Enc-State", "ENCRYPTED".into());
                set(&mut headers, "x-aeapi", "true".into());
                set(
                    &mut headers,
                    "content-type",
                    "application/x-www-form-urlencoded;charset=utf-8".into(),
                );
                set(&mut headers, "x-deviceid", device_id.clone());
                set(&mut headers, "x-os", xos.clone());
                set(&mut headers, "x-osver", osver.clone());
                set(&mut headers, "x-appver", appver.clone());
                set(&mut headers, "x-sdeviceid", sdevice.clone());
                set(&mut headers, "x-buildver", buildver.clone());
                if !get("MUSIC_U").is_empty() {
                    set(&mut headers, "x-music-u", get("MUSIC_U"));
                }
                let mut xc = cookie.clone();
                xc.insert("os".into(), xos.clone());
                xc.insert("osver".into(), osver);
                xc.insert("appver".into(), appver);
                xc.insert("buildver".into(), buildver);
                xc.insert("deviceId".into(), device_id);
                xc.insert("sDeviceId".into(), sdevice);
                set(&mut headers, "Cookie", cookie_obj_to_string(&xc));
                url = format!("{}/xeapi/{}", domain_or(XEAPI_DOMAIN), strip_api(uri));
                let (sid, skey) = {
                    let st = self.inner.state.read().unwrap();
                    (st.xeapi_session_id.clone(), st.xeapi_session_key.clone())
                };
                let body: Vec<(String, String)> = data
                    .iter()
                    .map(|(k, v)| (k.clone(), js_string(v)))
                    .collect();
                let xo = XeapiOptions {
                    os: xos,
                    session_key: if skey.is_empty() {
                        None
                    } else {
                        Some(skey.into_bytes())
                    },
                    session_id: sid,
                    ..Default::default()
                };
                let out = crypto::xeapi(uri, &body, &xo, &pk)
                    .map_err(|e| Answer::error(500, e.to_string()))?;
                form.push(("C".into(), out.c));
                form.push(("S".into(), out.s));
                form.push(("R".into(), out.r));
            }
            "neapi" => {
                let key_path = self.inner.data_dir.join("neapi_key");
                let stored = crate::util::neapi::load_neapi_key_from(&key_path)
                    .ok_or_else(|| Answer::new(500, Value::Null, vec![]))?;
                let key = crate::util::neapi::stored_to_key(&stored)
                    .map_err(|_| Answer::new(500, Value::Null, vec![]))?;
                // 超过 circleTime 时后台刷新，本次仍使用现有配置（与上游一致）
                let circle_ms = stored.circle_time.as_ref().and_then(|v| {
                    v.as_u64()
                        .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
                });
                if let Some(ms) = circle_ms {
                    if now_ms() as u64 >= stored.fetched_at.saturating_add(ms)
                        && self
                            .inner
                            .neapi_refreshing
                            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                            .is_ok()
                    {
                        let req = self.clone();
                        let version = stored.version.to_string();
                        tokio::spawn(async move {
                            let mut q = Query::default();
                            q.params.insert("version".into(), version);
                            q.params.insert("behavior".into(), "update".into());
                            let _ = crate::module::register_neapikey::handle(q, &req).await;
                            req.inner.neapi_refreshing.store(false, Ordering::SeqCst);
                        });
                    }
                }
                let get = |k: &str| cookie.get(k).cloned().unwrap_or_default();
                let nz = |s: String, d: &str| if s.is_empty() { d.to_string() } else { s };
                let mut nc: Vec<(String, String)> = Vec::new();
                nc.push(("osver".into(), get("osver")));
                nc.push(("deviceId".into(), get("deviceId")));
                nc.push(("os".into(), get("os")));
                nc.push(("appver".into(), get("appver")));
                nc.push(("versioncode".into(), nz(get("versioncode"), "140")));
                nc.push(("mobilename".into(), get("mobilename")));
                nc.push((
                    "buildver".into(),
                    nz(get("buildver"), &now.to_string()[..10]),
                ));
                nc.push(("resolution".into(), nz(get("resolution"), "1920x1080")));
                nc.push(("__csrf".into(), csrf.clone()));
                nc.push(("channel".into(), get("channel")));
                nc.push((
                    "requestId".into(),
                    format!("{}_{:04}", now, rand::random::<u32>() % 1000),
                ));
                if !get("MUSIC_U").is_empty() {
                    nc.push(("MUSIC_U".into(), get("MUSIC_U")));
                }
                if !get("MUSIC_A").is_empty() {
                    nc.push(("MUSIC_A".into(), get("MUSIC_A")));
                }
                let header_cookie = nc
                    .iter()
                    .map(|(k, v)| {
                        format!("{}={}", encode_uri_component(k), encode_uri_component(v))
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                set(&mut headers, "Cookie", header_cookie);
                set(&mut headers, "User-Agent", ua_or(UA_API_ANDROID));
                set(
                    &mut headers,
                    "content-type",
                    "application/x-www-form-urlencoded;charset=utf-8".into(),
                );
                set(&mut headers, "X-ER", key.version.to_string());
                let user_status = self.inner.state.read().unwrap().neapi_user_status.clone();
                if !user_status.is_empty() {
                    set(&mut headers, "X-USER-STATUS", user_status);
                }
                let mut neapi_body = data.clone();
                neapi_body.remove("e_r");
                let pairs: Vec<(String, String)> = neapi_body
                    .iter()
                    .map(|(k, v)| (k.clone(), js_string(v)))
                    .collect();
                let raw_form = serde_urlencoded::to_string(&pairs).unwrap_or_default();
                body_override = Some(
                    crate::util::neapi::encrypt_neapi(&raw_form, &key)
                        .map_err(|_| Answer::new(500, Value::Null, vec![]))?,
                );
                url = format!("{}/neapi/{}", domain_or(NEAPI_DOMAIN), strip_api(uri));
            }
            "eapi" | "api" => {
                let get = |k: &str| cookie.get(k).cloned().unwrap_or_default();
                let nz = |s: String, d: &str| if s.is_empty() { d.to_string() } else { s };
                let mut header = Map::new();
                header.insert("osver".into(), get("osver").into());
                header.insert("deviceId".into(), get("deviceId").into());
                header.insert("os".into(), get("os").into());
                header.insert("appver".into(), get("appver").into());
                header.insert("versioncode".into(), nz(get("versioncode"), "140").into());
                header.insert("mobilename".into(), get("mobilename").into());
                header.insert(
                    "buildver".into(),
                    nz(get("buildver"), &now.to_string()[..10]).into(),
                );
                header.insert(
                    "resolution".into(),
                    nz(get("resolution"), "1920x1080").into(),
                );
                header.insert("__csrf".into(), csrf.into());
                header.insert("channel".into(), get("channel").into());
                header.insert(
                    "requestId".into(),
                    format!("{}_{:04}", now, rand::random::<u32>() % 1000).into(),
                );
                if !get("MUSIC_U").is_empty() {
                    header.insert("MUSIC_U".into(), get("MUSIC_U").into());
                }
                if !get("MUSIC_A").is_empty() {
                    header.insert("MUSIC_A".into(), get("MUSIC_A").into());
                }
                if crypto_mode == "eapi" && !get("NMTID").is_empty() {
                    header.insert("NMTID".into(), get("NMTID").into());
                }
                let header_cookie = header
                    .iter()
                    .map(|(k, v)| {
                        format!(
                            "{}={}",
                            encode_uri_component(k),
                            encode_uri_component(&js_string(v))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                set(&mut headers, "Cookie", header_cookie);
                let default_ua = if get("os") == "osx" {
                    UA_OSX
                } else {
                    UA_API_IPHONE
                };
                set(&mut headers, "User-Agent", ua_or(default_ua));
                if crypto_mode == "eapi" {
                    data.insert("header".into(), Value::Object(header));
                    let params = crypto::eapi(uri, &Value::Object(data.clone()).to_string());
                    form.push(("params".into(), params));
                    url = format!("{}/eapi/{}", domain_or(EAPI_DOMAIN), strip_api(uri));
                } else {
                    for (k, v) in &data {
                        form.push((k.clone(), js_string(v)));
                    }
                    url = format!("{}{}", domain_or(API_DOMAIN), uri);
                }
            }
            other => return Err(Answer::error(400, format!("Unknown Crypto: {other}"))),
        }
        let nmtid_probe = {
            let st = self.inner.state.read().unwrap();
            crypto_mode == "eapi"
                && st.nmtid.is_empty()
                && st.nmtid_retries_left > 0
                && options
                    .cookie
                    .get("NMTID")
                    .map(|v| v.is_empty())
                    .unwrap_or(true)
        };
        let body =
            body_override.unwrap_or_else(|| serde_urlencoded::to_string(&form).unwrap_or_default());
        let use_e_r = (crypto_mode == "eapi" || crypto_mode == "weapi") && e_r;
        Ok(Prepared {
            url,
            headers,
            body,
            use_xeapi: crypto_mode == "xeapi",
            use_neapi: crypto_mode == "neapi",
            crypto: crypto_mode,
            use_e_r,
            nmtid_probe,
        })
    }

    /// 对应上游的 `request(uri, data, options)`，并在此基础上处理网易云风控（-460）：
    /// 没有指定过 IP 时，自动换一个随机中国 IP 重试一次；仍失败则在返回体里加上中文提示 `neteasyHint`。
    pub async fn request(
        &self,
        uri: &str,
        data: Map<String, Value>,
        options: Options,
    ) -> AnswerResult {
        match self.request_once(uri, data.clone(), &options).await {
            Err(mut first) if is_risk_control(&first) => {
                let ip_already_chosen =
                    !options.real_ip.is_empty() || self.random_cn_ip_enabled(&options);
                if ip_already_chosen {
                    attach_risk_hint(&mut first, false);
                    return Err(first);
                }
                let mut retry = options.clone();
                retry.real_ip = generate_random_chinese_ip();
                log::warn!(
                    "[风控] {uri} 返回 -460，换用随机中国 IP {} 重试一次",
                    retry.real_ip
                );
                match self.request_once(uri, data, &retry).await {
                    Ok(answer) => {
                        log::info!("[风控] {uri} 换用随机中国 IP 后请求成功");
                        Ok(answer)
                    }
                    Err(mut second) => {
                        attach_risk_hint(&mut second, true);
                        Err(second)
                    }
                }
            }
            other => other,
        }
    }

    async fn refresh_neapi_key(&self) {
        if self
            .inner
            .neapi_refreshing
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            for _ in 0..200 {
                if !self.inner.neapi_refreshing.load(Ordering::SeqCst) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            return;
        }
        let version =
            crate::util::neapi::load_neapi_key_from(&self.inner.data_dir.join("neapi_key"))
                .map(|s| s.version.to_string())
                .unwrap_or_default();
        let mut q = Query::default();
        if !version.is_empty() {
            q.params.insert("version".into(), version);
        }
        q.params.insert("behavior".into(), "update".into());
        let _ = crate::module::register_neapikey::handle(q, self).await;
        self.inner.neapi_refreshing.store(false, Ordering::SeqCst);
    }

    async fn request_once(
        &self,
        uri: &str,
        mut data: Map<String, Value>,
        options: &Options,
    ) -> AnswerResult {
        self.wait_until_ready().await;
        let token =
            crate::util::anticheat::get_token(&options.anticheat, &options.check_token).await?;
        if token.is_empty() {
            data.remove("checkToken");
        } else {
            data.insert("checkToken".into(), Value::String(token.clone()));
        }
        let mut prepared = self.prepare(uri, data.clone(), options)?;
        prepared
            .headers
            .retain(|(k, _)| !k.eq_ignore_ascii_case("x-anticheattoken"));
        if !token.is_empty() {
            prepared.headers.push(("X-antiCheatToken".into(), token));
        }
        let mut rb = self
            .inner
            .http
            .post(&prepared.url)
            .body(prepared.body.clone());
        for (k, v) in &prepared.headers {
            rb = rb.header(k.as_str(), v.as_str());
        }
        if options.timeout_ms > 0 {
            rb = rb.timeout(Duration::from_millis(options.timeout_ms));
        }
        let res = rb
            .send()
            .await
            .map_err(|e| Answer::error(502, e.to_string()))?;
        let res_status = res.status().as_u16();
        if prepared.use_neapi {
            let user_status = res
                .headers()
                .get("x-user-status")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            self.inner.state.write().unwrap().neapi_user_status = user_status.clone();
            if (user_status == "777" || user_status == "999") && !options.neapi_retried {
                drop(res);
                self.refresh_neapi_key().await;
                let mut retried = options.clone();
                retried.neapi_retried = true;
                return Box::pin(self.request_once(uri, data, &retried)).await;
            }
        }
        let set_cookies: Vec<String> = res
            .headers()
            .get_all(reqwest::header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
            .collect();
        let session = (
            res.headers()
                .get("x-encr-ssid")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string()),
            res.headers()
                .get("x-encr-sskey")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string()),
        );
        let bytes = res
            .bytes()
            .await
            .map_err(|e| Answer::error(502, e.to_string()))?;

        let mut answer = Answer::new(500, json!({}), vec![]);
        if prepared.nmtid_probe {
            let mut st = self.inner.state.write().unwrap();
            st.nmtid_retries_left = st.nmtid_retries_left.saturating_sub(1);
            for c in &set_cookies {
                if let Some(v) = c.split(';').find_map(|p| p.trim().strip_prefix("NMTID=")) {
                    st.nmtid = v.to_string();
                }
            }
        }
        answer.cookie = set_cookies.iter().map(|c| clean_set_cookie(c)).collect();

        let parsed: Result<Value, String> = if prepared.use_xeapi {
            if let (Some(id), Some(key)) = session {
                let mut st = self.inner.state.write().unwrap();
                st.xeapi_session_id = id;
                st.xeapi_session_key = key;
            }
            crypto::xeapi_res_decrypt(&bytes).map_err(|e| e.to_string())
        } else if prepared.use_neapi {
            match crate::util::neapi::load_neapi_key_from(&self.inner.data_dir.join("neapi_key"))
                .and_then(|s| crate::util::neapi::stored_to_key(&s).ok())
            {
                Some(stored) => {
                    crate::util::neapi::decrypt_neapi(&String::from_utf8_lossy(&bytes), &stored)
                }
                None => Err("neapi config is missing".to_string()),
            }
        } else if prepared.use_e_r {
            crypto::eapi_res_decrypt(&bytes, false).map_err(|e| e.to_string())
        } else {
            serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string())
        };
        match parsed {
            Ok(mut body) => {
                if let Some(code) = body.get("code").cloned() {
                    let n = match &code {
                        Value::Number(n) => n.as_i64(),
                        Value::String(s) => s.parse::<i64>().ok(),
                        _ => None,
                    };
                    if let Some(n) = n {
                        body["code"] = json!(n);
                    }
                }
                let code = body.get("code").and_then(|c| c.as_i64()).unwrap_or(0);
                answer.status = if code != 0 { code as u16 } else { res_status };
                if SPECIAL_STATUS_CODES.contains(&code) {
                    answer.status = 200;
                }
                answer.body = body;
            }
            Err(_) => {
                answer.body = Value::String(String::from_utf8_lossy(&bytes).into_owned());
                answer.status = res_status;
            }
        }
        if !(answer.status > 100 && answer.status < 600) {
            answer.status = 400;
        }
        if answer.status == 200 {
            Ok(answer)
        } else {
            log::error!("[ERR] {} -> {} {}", uri, answer.status, answer.body);
            Err(answer)
        }
    }
}

/// 上游 `request.js` 中 web 反作弊模式会移除的 App 设备 Cookie。
pub const APP_DEVICE_COOKIE_KEYS: &[&str] = &[
    "deviceId",
    "sDeviceId",
    "os",
    "osver",
    "appver",
    "versioncode",
    "mobilename",
    "buildver",
    "resolution",
    "screenType",
    "brand",
    "channel",
];

pub type Headers = IndexMap<String, String>;

/// 网易云的风控返回码：-460（Cheating，多半是 IP / 设备被判定异常）
const RISK_CONTROL_CODE: i64 = -460;

fn is_risk_control(a: &Answer) -> bool {
    a.body.get("code").and_then(Value::as_i64) == Some(RISK_CONTROL_CODE)
}

/// 给风控失败的响应加一条中文提示（原有的 code / msg 不动，App 可以直接展示 `neteasyHint`）
fn attach_risk_hint(a: &mut Answer, retried: bool) {
    let hint = if retried {
        "触发网易云风控（-460）：已自动换用随机中国 IP 重试，仍被拒绝。请稍后再试，或更换网络环境。"
    } else {
        "触发网易云风控（-460）。请稍后再试，或更换网络环境。"
    };
    if let Value::Object(m) = &mut a.body {
        m.insert("neteasyHint".into(), Value::String(hint.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::fake_netease;
    use crate::util::option::Options;

    fn req() -> Request {
        let dir = std::env::temp_dir().join(format!("neteasy-test-{}", random_hex(4)));
        let r = Request::new(dir);
        r.set_device_id("ABCDEF0123456789");
        r.set_anonymous_token("anon-token");
        r
    }

    fn data(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn weapi_url_and_form() {
        let r = req();
        let p = r
            .prepare(
                "/api/v3/song/detail",
                data(json!({"c":"[{\"id\":1}]"})),
                &Options {
                    crypto: "weapi".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(p.url, "https://music.163.com/weapi/v3/song/detail");
        assert!(p.body.starts_with("params="));
        assert!(p.body.contains("&encSecKey="));
        let cookie = &p.headers.iter().find(|(k, _)| k == "Cookie").unwrap().1;
        assert!(cookie.contains("MUSIC_A=anon-token"));
        assert!(cookie.contains("deviceId=ABCDEF0123456789"));
        assert!(p
            .headers
            .iter()
            .any(|(k, v)| k == "Referer" && v == "https://music.163.com"));
    }

    #[test]
    fn default_crypto_is_eapi_with_header_in_payload() {
        let r = req();
        let p = r
            .prepare(
                "/api/search/get",
                data(json!({"s":"x"})),
                &Options::default(),
            )
            .unwrap();
        assert_eq!(p.url, "https://interfacepc.music.163.com/eapi/search/get");
        assert!(p.body.starts_with("params="));
        assert!(p
            .headers
            .iter()
            .any(|(k, v)| k == "User-Agent" && v.contains("iPhone")));
        assert!(p.nmtid_probe);
    }

    #[test]
    fn xeapi_requires_public_key() {
        let r = req();
        let err = r
            .prepare(
                "/api/song/enhance/player/url/v1",
                data(json!({"ids":"[1]"})),
                &Options {
                    crypto: "xeapi".into(),
                    ..Default::default()
                },
            )
            .unwrap_err();
        assert_eq!(err.status, 500);
    }

    #[test]
    fn xeapi_prepare_sets_headers_and_form() {
        let r = req();
        r.set_xeapi_public_key(
            &XeapiPublicKey {
                public_key_b64: base64_pk(),
                version: "v1".into(),
                sk: "sk".into(),
            },
            "ABCDEF0123456789",
        );
        let p = r
            .prepare(
                "/api/song/enhance/player/url/v1",
                data(json!({"ids":"[1]","level":"exhigh"})),
                &Options {
                    crypto: "xeapi".into(),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            p.url,
            "https://interface3.music.163.com/xeapi/song/enhance/player/url/v1"
        );
        assert!(p.body.starts_with("C="));
        assert!(p.body.contains("&S=") && p.body.contains("&R="));
        assert!(p.headers.iter().any(|(k, v)| k == "x-aeapi" && v == "true"));
        assert!(p.headers.iter().any(|(k, v)| k == "x-os" && v == "android"));
    }

    fn base64_pk() -> String {
        use base64::Engine;
        let secret = x25519_dalek::StaticSecret::from([7u8; 32]);
        base64::engine::general_purpose::STANDARD
            .encode(x25519_dalek::PublicKey::from(&secret).as_bytes())
    }

    #[tokio::test]
    async fn mark_ready_releases_waiters_even_without_subscribers() {
        let r = req();
        r.mark_ready();
        // 必须立即返回，而不是等到 20 秒的引导超时
        tokio::time::timeout(Duration::from_millis(500), r.wait_until_ready())
            .await
            .expect("ready");
    }

    #[test]
    fn client_ip_becomes_real_ip_headers() {
        let r = req();
        let o = Options {
            crypto: "weapi".into(),
            ip: "127.0.0.1".into(),
            ..Default::default()
        };
        let p = r.prepare("/api/x", data(json!({})), &o).unwrap();
        assert!(p
            .headers
            .iter()
            .any(|(k, v)| k == "X-Real-IP" && v == "127.0.0.1"));
        assert!(p
            .headers
            .iter()
            .any(|(k, v)| k == "X-Forwarded-For" && v == "127.0.0.1"));
        let o = Options {
            real_ip: "1.2.3.4".into(),
            ..o
        };
        let p = r.prepare("/api/x", data(json!({})), &o).unwrap();
        assert!(p
            .headers
            .iter()
            .any(|(k, v)| k == "X-Real-IP" && v == "1.2.3.4"));
    }

    #[test]
    fn random_cn_ip_replaces_client_ip_when_enabled() {
        let r = req();
        let on = Options {
            crypto: "weapi".into(),
            ip: "127.0.0.1".into(),
            random_cn_ip: Some(true),
            ..Default::default()
        };
        let p = r.prepare("/api/x", data(json!({})), &on).unwrap();
        let sent = &p.headers.iter().find(|(k, _)| k == "X-Real-IP").unwrap().1;
        assert_eq!(sent, &r.cn_ip());
        assert_ne!(sent, "127.0.0.1");
        // 整个运行期复用同一个中国 IP，不会每个请求都变
        let p2 = r.prepare("/api/y", data(json!({})), &on).unwrap();
        assert_eq!(
            &p2.headers.iter().find(|(k, _)| k == "X-Real-IP").unwrap().1,
            sent
        );
    }

    #[test]
    fn server_default_can_be_overridden_per_request() {
        let r = req();
        r.set_default_random_cn_ip(true);
        let base = Options {
            crypto: "weapi".into(),
            ip: "127.0.0.1".into(),
            ..Default::default()
        };
        let p = r.prepare("/api/x", data(json!({})), &base).unwrap();
        assert_eq!(
            &p.headers.iter().find(|(k, _)| k == "X-Real-IP").unwrap().1,
            &r.cn_ip()
        );
        let off = Options {
            random_cn_ip: Some(false),
            ..base
        };
        let p = r.prepare("/api/x", data(json!({})), &off).unwrap();
        assert_eq!(
            &p.headers.iter().find(|(k, _)| k == "X-Real-IP").unwrap().1,
            "127.0.0.1"
        );
    }

    #[test]
    fn ipv6_loopback_uses_the_chinese_ip() {
        let r = req();
        let o = Options {
            crypto: "weapi".into(),
            ip: "::1".into(),
            ..Default::default()
        };
        let p = r.prepare("/api/x", data(json!({})), &o).unwrap();
        assert_eq!(
            &p.headers.iter().find(|(k, _)| k == "X-Real-IP").unwrap().1,
            &r.cn_ip()
        );
    }

    #[test]
    fn risk_control_detection_and_hint() {
        let mut a = Answer::new(
            400,
            json!({ "code": -460, "msg": "网络太拥挤，请稍后重试!" }),
            vec![],
        );
        assert!(is_risk_control(&a));
        assert!(!is_risk_control(&Answer::new(
            400,
            json!({ "code": 301 }),
            vec![]
        )));
        attach_risk_hint(&mut a, true);
        assert_eq!(a.body["code"], -460); // 原始字段保持不变
        assert!(a.body["neteasyHint"]
            .as_str()
            .unwrap()
            .contains("已自动换用随机中国 IP"));
    }

    fn weapi_opts(port: u16) -> Options {
        Options {
            crypto: "weapi".into(),
            ip: "127.0.0.1".into(),
            domain: format!("http://127.0.0.1:{port}"),
            ..Default::default()
        }
    }

    const RISK: &str = r#"{"code":-460,"msg":"网络太拥挤，请稍后重试!"}"#;
    const OK: &str = r#"{"code":200,"data":"ok"}"#;

    #[tokio::test]
    async fn risk_control_retries_once_with_a_chinese_ip_and_succeeds() {
        let (port, seen) = fake_netease(vec![RISK, OK]);
        let r = req();
        r.mark_ready();
        let ans = r
            .request("/api/x", data(json!({})), weapi_opts(port))
            .await
            .expect("重试后应当成功");
        assert_eq!(ans.body["data"], "ok");
        let ips: Vec<String> = seen
            .lock()
            .unwrap()
            .iter()
            .map(|c| c.real_ip.clone())
            .collect();
        assert_eq!(ips.len(), 2, "应当恰好请求两次: {ips:?}");
        assert_eq!(ips[0], "127.0.0.1", "第一次用客户端地址");
        assert_ne!(ips[1], "127.0.0.1", "重试换成了随机中国 IP");
        assert!(ips[1].parse::<std::net::Ipv4Addr>().is_ok());
    }

    #[tokio::test]
    async fn risk_control_that_persists_gets_a_chinese_hint() {
        let (port, seen) = fake_netease(vec![RISK]);
        let r = req();
        r.mark_ready();
        let err = r
            .request("/api/x", data(json!({})), weapi_opts(port))
            .await
            .unwrap_err();
        assert_eq!(seen.lock().unwrap().len(), 2, "只重试一次，不会无限重试");
        assert_eq!(err.body["code"], -460);
        assert!(err.body["neteasyHint"]
            .as_str()
            .unwrap()
            .contains("已自动换用随机中国 IP"));
    }

    #[tokio::test]
    async fn no_retry_when_the_ip_was_already_chosen() {
        let (port, seen) = fake_netease(vec![RISK]);
        let r = req();
        r.mark_ready();
        let mut o = weapi_opts(port);
        o.real_ip = "1.2.3.4".into();
        let err = r.request("/api/x", data(json!({})), o).await.unwrap_err();
        let ips: Vec<String> = seen
            .lock()
            .unwrap()
            .iter()
            .map(|c| c.real_ip.clone())
            .collect();
        assert_eq!(ips, ["1.2.3.4"], "显式指定 IP 后不再自动重试");
        assert!(!err.body["neteasyHint"]
            .as_str()
            .unwrap()
            .contains("已自动换用"));
    }

    #[tokio::test]
    async fn other_errors_are_not_retried() {
        let (port, seen) = fake_netease(vec![r#"{"code":301,"msg":"需要登录"}"#]);
        let r = req();
        r.mark_ready();
        let err = r
            .request("/api/x", data(json!({})), weapi_opts(port))
            .await
            .unwrap_err();
        assert_eq!(err.body["code"], 301);
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert!(err.body.get("neteasyHint").is_none());
    }

    #[test]
    fn set_cookie_domain_is_stripped() {
        assert_eq!(
            clean_set_cookie("MUSIC_U=abc; Max-Age=100; Domain=.music.163.com; Path=/"),
            "MUSIC_U=abc; Max-Age=100; Path=/"
        );
    }
}
