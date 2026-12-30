//! 对应 NeteaseCloudMusicApi 的 `util/index.js`：cookie 工具、设备 ID 等通用小工具。

use indexmap::IndexMap;
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use rand::Rng;
use serde_json::{Map, Value};
use std::sync::OnceLock;

/// 有序的 cookie 映射（和 JS 对象一样保留插入顺序）。
pub type Cookie = IndexMap<String, String>;

/// JS 的 `encodeURIComponent` 不转义 `A-Za-z0-9 - _ . ! ~ * ' ( )`。
const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

pub fn encode_uri_component(s: &str) -> String {
    utf8_percent_encode(s, URI_COMPONENT).to_string()
}

/// 对应 `safe-decode-uri-component`：解码，但永不失败（非法序列原样保留）。
pub fn decode_uri_component(s: &str) -> String {
    percent_decode_str(s).decode_utf8_lossy().into_owned()
}

/// 对应 `toBoolean`：空字符串原样返回空字符串（在 JSON 里保留为 `""`），其余返回 bool。
pub fn to_boolean_value(v: &Value) -> Value {
    match v {
        Value::Bool(b) => Value::Bool(*b),
        Value::String(s) if s.is_empty() => Value::String(String::new()),
        // 上游 `val === 'true' || val == '1'`：字符串与字符串比较是严格字面相等；
        // 数组/对象走 ToPrimitive 后与 `'1'` 做抽象相等（例如 `[1] == '1'` 为 true）。
        Value::String(s) => Value::Bool(s == "true" || s == "1"),
        Value::Number(n) => Value::Bool(n.as_f64() == Some(1.0)),
        Value::Array(_) => Value::Bool(js_string(v) == "1"),
        _ => Value::Bool(false),
    }
}

/// 对应 `toBoolean`（只需要布尔结果的调用方）。
pub fn to_boolean(v: &Value) -> bool {
    matches!(to_boolean_value(v), Value::Bool(true))
}

/// 对应 `cookieToJson`：只按第一个 `=` 切分，值里的 `=` 原样保留。
pub fn cookie_to_json(cookie: &str) -> Cookie {
    let mut obj = Cookie::new();
    for item in cookie.split(';') {
        if let Some(sep) = item.find('=') {
            if sep > 0 {
                obj.insert(
                    item[..sep].trim().to_string(),
                    item[sep + 1..].trim().to_string(),
                );
            }
        }
    }
    obj
}

/// 对应 `hasCookie`
pub fn has_cookie(c: &Cookie) -> bool {
    !c.is_empty()
}

/// 对应 `cookieObjToString`
pub fn cookie_obj_to_string(c: &Cookie) -> String {
    c.iter()
        .map(|(k, v)| format!("{}={}", encode_uri_component(k), encode_uri_component(v)))
        .collect::<Vec<_>>()
        .join("; ")
}

/// 对应 `generateDeviceId`：52 位大写十六进制字符。
pub fn generate_device_id() -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut rng = rand::thread_rng();
    (0..52).map(|_| HEX[rng.gen_range(0..16)] as char).collect()
}

/// 对应 `generateChainId`
pub fn generate_chain_id(cookie: &Cookie) -> String {
    let device = cookie
        .get("sDeviceId")
        .cloned()
        .unwrap_or_else(|| format!("unknown-{}", rand::thread_rng().gen_range(0..1_000_000)));
    format!("v1_{}_web_login_{}", device, now_ms())
}

/// JS `Number(str)` 的常用子集（供接口参数数字比较使用）。
pub fn js_number_from_str(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if t.eq_ignore_ascii_case("nan") {
        return f64::NAN;
    }
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u128::from_str_radix(hex, 16)
            .map(|n| n as f64)
            .unwrap_or(f64::NAN);
    }
    if let Some(bin) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        return u128::from_str_radix(bin, 2)
            .map(|n| n as f64)
            .unwrap_or(f64::NAN);
    }
    if let Some(oct) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        return u128::from_str_radix(oct, 8)
            .map(|n| n as f64)
            .unwrap_or(f64::NAN);
    }
    match t.parse::<f64>() {
        Ok(n) if n.is_nan() => f64::NAN,
        Ok(n) if n.is_finite() => n,
        _ => f64::NAN,
    }
}

/// JS `Number` 字符串松等于指定整数，例如 `"01" == 1`、`"1e0" == 1`。
pub fn js_loose_eq_int(s: &str, n: f64) -> bool {
    js_number_from_str(s) == n
}

/// 把 JSON 数字按 JS `JSON.parse`/`JSON.stringify` 的 IEEE-754 double 语义归一化：
/// 超过 2^53 的大整数在 Node 里会被舍入成可表示的 double；整数值的 double 输出时也不带 `.0`。
fn js_normalize_number(n: &mut serde_json::Number) {
    if let Some(i) = n.as_i64() {
        let f = i as f64;
        if f >= i64::MIN as f64 && f < 9223372036854775808.0 {
            *n = serde_json::Number::from(f as i64);
        } else if let Some(fn_) = serde_json::Number::from_f64(f) {
            *n = fn_;
        }
    } else if let Some(u) = n.as_u64() {
        let f = u as f64;
        if f < 9223372036854775808.0 {
            *n = serde_json::Number::from(f as i64);
        } else if let Some(fn_) = serde_json::Number::from_f64(f) {
            *n = fn_;
        }
    } else if let Some(f) = n.as_f64() {
        if f.is_finite() && f.fract() == 0.0 && f >= i64::MIN as f64 && f < 9223372036854775808.0 {
            *n = serde_json::Number::from(f as i64);
        }
    }
}

/// 递归应用 [`js_normalize_number`]。
pub fn js_normalize_json(v: &mut Value) {
    match v {
        Value::Number(n) => js_normalize_number(n),
        Value::Array(a) => {
            for x in a {
                js_normalize_json(x);
            }
        }
        Value::Object(m) => {
            for x in m.values_mut() {
                js_normalize_json(x);
            }
        }
        _ => {}
    }
}

/// JS `parseInt(str)`（无 radix 参数）：按 IEEE-754 double 返回；非数字返回 None（NaN）。
/// 忽略前导空白，支持正负号、`0x/0X` 十六进制前缀；`0x` 后没有合法十六进制数字时是 NaN。
pub fn js_parse_int(s: &str) -> Option<f64> {
    let t = s.trim_start();
    let (sign, rest) = match t.as_bytes().first() {
        Some(b'-') => (-1.0f64, &t[1..]),
        Some(b'+') => (1.0f64, &t[1..]),
        _ => (1.0f64, t),
    };
    if let Some(hex_body) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        let digits: Vec<u8> = hex_body
            .bytes()
            .take_while(|b| b.is_ascii_hexdigit())
            .collect();
        if digits.is_empty() {
            return None;
        }
        let mut n = 0.0f64;
        for b in digits {
            let d = match b {
                b'0'..=b'9' => (b - b'0') as f64,
                b'a'..=b'f' => (b - b'a' + 10) as f64,
                b'A'..=b'F' => (b - b'A' + 10) as f64,
                _ => unreachable!(),
            };
            n = n * 16.0 + d;
        }
        return Some(n * sign);
    }
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        // Rust 的十进制浮点解析正确舍入到最近的 double，和 JS parseInt 一致。
        digits.parse::<f64>().ok().map(|n| n * sign)
    }
}

/// JS `Number.prototype.toString()`（十进制）的有限数格式：绝对值在 [1e-6, 1e21) 用十进制，
/// 其他用科学计数法并显式带 `+`/`-` 指数。
pub fn js_number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n == 0.0 {
        return "0".into();
    }
    if n.is_infinite() {
        return if n > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    let abs = n.abs();
    if !(1e-6..1e21).contains(&abs) {
        let debug = format!("{n:?}");
        if let Some((mantissa, exp)) = debug.split_once('e') {
            if let Ok(exp_i) = exp.parse::<i32>() {
                return format!("{mantissa}e{}{}", if exp_i >= 0 { "+" } else { "" }, exp_i);
            }
        }
        debug
    } else {
        format!("{n}")
    }
}

/// JS `JSON.stringify` 的数字文本：NaN/Infinity → null，-0 → 0，其余同 Number#toString。
pub fn js_json_number(n: f64) -> String {
    if !n.is_finite() {
        "null".into()
    } else if n == 0.0 {
        "0".into()
    } else {
        js_number_to_string(n)
    }
}

/// 把 JS number 转成 serde_json Value：非有限数变成 null；有限整数在可表示范围内保留整数形式。
pub fn js_number_to_json(n: f64) -> Value {
    if !n.is_finite() {
        return Value::Null;
    }
    if n == 0.0 {
        return Value::from(0);
    }
    if n.fract() == 0.0 {
        if (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&n) {
            return Value::Number((n as i64).into());
        }
        if (0.0..18_446_744_073_709_551_616.0).contains(&n) {
            return Value::Number((n as u64).into());
        }
    }
    serde_json::Number::from_f64(n)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

pub fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// 等价于 JS 的 `String(value)`，用于请求体里出现的任意值。
pub fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        Value::Bool(b) => if *b { "true" } else { "false" }.into(),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            js_number_to_string(f)
        }
        Value::Array(a) => a
            .iter()
            .map(|x| {
                // Array.prototype.join 会把 null/undefined 元素当作空字符串
                if x.is_null() {
                    String::new()
                } else {
                    js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// JS 宽松相等 `value == n`（仅覆盖 JSON 能表示的原始值/数组/普通对象）。
pub fn js_loose_eq_number(v: &Value, n: f64) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => (if *b { 1.0 } else { 0.0 }) == n,
        Value::Number(x) => x.as_f64().map(|f| f == n).unwrap_or(false),
        Value::String(s) => js_number_from_str(s) == n,
        Value::Array(_) => js_number_from_str(&js_string(v)) == n,
        Value::Object(_) => false,
    }
}

/// JS `ToPrimitive`（default hint）在本项目支持的 JSON 类型上的结果。
/// 数组走 `join(",")`，普通对象得到 `[object Object]`，其余原始值原样保留。
pub fn js_to_primitive(v: &Value) -> Value {
    match v {
        Value::Array(_) | Value::Object(_) => Value::String(js_string(v)),
        _ => v.clone(),
    }
}

/// JS `+` 运算符（`None` 表示 `undefined`）：对象先做 `ToPrimitive`，任一侧是
/// 字符串则按字符串拼接，否则做数值相加；`NaN`/`Infinity` 按 `JSON.stringify`
/// 序列化为 `null`。
pub fn js_add(a: Option<&Value>, b: Option<&Value>) -> Value {
    let pa = a.map(js_to_primitive);
    let pb = b.map(js_to_primitive);
    let is_string = |v: &Option<Value>| matches!(v, Some(Value::String(_)));
    if is_string(&pa) || is_string(&pb) {
        let sa = pa
            .as_ref()
            .map(js_string)
            .unwrap_or_else(|| "undefined".into());
        let sb = pb
            .as_ref()
            .map(js_string)
            .unwrap_or_else(|| "undefined".into());
        return Value::String(format!("{sa}{sb}"));
    }
    let na = pa.as_ref().map(js_number_value).unwrap_or(f64::NAN);
    let nb = pb.as_ref().map(js_number_value).unwrap_or(f64::NAN);
    js_number_to_json(na + nb)
}

/// JS `Number(value)`（覆盖 JSON 原生类型：`null`/布尔/字符串/数组/普通对象）。
pub fn js_number_value(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_number_from_str(s),
        Value::Array(_) => js_number_from_str(&js_string(v)),
        Value::Object(_) => f64::NAN,
    }
}

/// JS `parseInt(v)`（`v` 已经过 `|| 默认值` 的 truthy 判断）；缺失/空串由调用方换成默认值。
pub fn js_parse_int_or(v: Option<&Value>, fallback: f64) -> Value {
    match v {
        None => js_number_to_json(fallback),
        Some(v) => js_parse_int(&js_string(v))
            .map(js_number_to_json)
            .unwrap_or(Value::Null),
    }
}

/// JS `JSON.parse(value)`：先按 `String(value)` 做类型转换；解析失败返回 None。
pub fn js_json_parse_value(v: &Value) -> Option<Value> {
    serde_json::from_str(&js_string(v)).ok()
}

pub type Data = Map<String, Value>;

/// 中国 IP 段列表（CIDR），来自 NeteaseCloudMusicApi 的 `data/china_ip_ranges.txt`。
const CHINA_IP_RANGES: &str = include_str!("../../data/china_ip_ranges.txt");

/// 一个 IP 段：起始地址 + 地址个数（2^(32-前缀长度)）
struct IpRange {
    start: u32,
    count: u64,
}

/// 解析 CIDR 列表；忽略空行、注释、非法行和开头可能带的 BOM。
fn parse_ip_ranges(text: &str) -> Vec<IpRange> {
    text.lines()
        .map(|l| l.trim().trim_start_matches('\u{feff}'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (ip, prefix) = l.split_once('/')?;
            let prefix: u32 = prefix.parse().ok().filter(|p| *p <= 32)?;
            let addr: std::net::Ipv4Addr = ip.parse().ok()?;
            let count = 1u64 << (32 - prefix);
            // 起始地址按前缀对齐（和 `strict=False` 的行为一致）
            let mask = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            Some(IpRange {
                start: u32::from(addr) & mask,
                count,
            })
        })
        .collect()
}

fn china_ip_ranges() -> &'static (Vec<IpRange>, u64) {
    static RANGES: OnceLock<(Vec<IpRange>, u64)> = OnceLock::new();
    RANGES.get_or_init(|| {
        let ranges = parse_ip_ranges(CHINA_IP_RANGES);
        let total = ranges.iter().map(|r| r.count).sum();
        (ranges, total)
    })
}

/// 对应 `generateRandomChineseIP`：按段大小加权随机选一个中国 IP 段，再在段内随机取一个地址。
pub fn generate_random_chinese_ip() -> String {
    generate_chinese_ip_with(&mut rand::thread_rng())
}

/// 与 [`generate_random_chinese_ip`] 相同，但随机数发生器可注入（便于测试）。
pub fn generate_chinese_ip_with(rng: &mut impl Rng) -> String {
    let (ranges, total) = china_ip_ranges();
    if *total == 0 {
        // 兜底：和上游一样回退到随机 116.x 前缀
        return format!(
            "116.{}.{}.{}",
            rng.gen_range(25..=94),
            rng.gen_range(0..=255),
            rng.gen_range(0..=255)
        );
    }
    let mut offset = rng.gen_range(0..*total);
    let chosen = ranges
        .iter()
        .find(|r| {
            if offset < r.count {
                true
            } else {
                offset -= r.count;
                false
            }
        })
        .or(ranges.last())
        .expect("ranges not empty");
    let ip = chosen
        .start
        .wrapping_add(rng.gen_range(0..chosen.count) as u32);
    std::net::Ipv4Addr::from(ip).to_string()
}

/// 传给每个模块的 `query` 对象（上游：合并后的 req.query + req.body + 解析后的 cookie）。
/// 请求参数都是字符串，和 Express 的 query 对象一致。
/// 上传文件对象：对应上游 express-fileupload 的 `req.files.<name>` 单文件。
#[derive(Clone, Debug, Default)]
pub struct UploadFile {
    pub name: String,
    pub mimetype: String,
    pub data: Vec<u8>,
    pub size: usize,
    pub md5: String,
}

#[derive(Clone, Debug, Default)]
pub struct Query {
    pub params: IndexMap<String, String>,
    /// multipart/form-data 里的文件字段（上游 `req.files`）
    pub files: IndexMap<String, UploadFile>,
    pub cookie: Cookie,
    /// JSON body 里的 `headers` 对象（上游 `query.headers`，仅对象形态会被保留）
    pub headers: IndexMap<String, String>,
    /// JSON body 的原始类型值（用于 batch 等需要保留嵌套对象/数字类型的模块）
    pub raw_body: IndexMap<String, Value>,
    /// HTTP 客户端的对端地址（上游的 `req.ip`）
    pub ip: String,
}

pub fn js_value_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

impl Query {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.params.get(key).map(|s| s.as_str())
    }

    /// 对应 JS 里 `query.key` 的真值判断：JSON body 保留原生类型语义
    ///（`false`、`0`、`""`、`null` 为假；对象/数组为真）。
    pub fn truthy(&self, key: &str) -> Option<&str> {
        if let Some(v) = self.raw_body.get(key) {
            if !js_value_truthy(v) {
                return None;
            }
        }
        self.get(key).filter(|s| !s.is_empty())
    }

    /// 对应上游 `getCookieHeader(query.headers)`：不区分大小写找 cookie 头。
    pub fn header_cookie(&self) -> String {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("cookie"))
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    /// 对应 JS 里的 `query.key` 值；GET query 为字符串，JSON body 保留原始类型。
    /// 显式 JSON `null` 也会返回 `Some`，内部用特殊标记与缺失/`undefined` 区分；
    /// `obj`/`data`/`strip_null` 会把该标记还原为真正的 JSON `null`。
    pub fn val(&self, key: &str) -> Option<Value> {
        if let Some(v) = self.raw_body.get(key) {
            if v.is_null() {
                return Some(Value::String(EXPLICIT_NULL_SENTINEL.to_string()));
            }
            return Some(v.clone());
        }
        self.get(key).map(|s| Value::String(s.to_string()))
    }

    /// 保留 JSON body 原生类型的 `query.key`；即使值为 `null` 也视为“已定义”。
    pub fn value(&self, key: &str) -> Option<Value> {
        if let Some(v) = self.raw_body.get(key) {
            return Some(v.clone());
        }
        self.get(key).map(|s| Value::String(s.to_string()))
    }

    /// 对应 JS 真值语义的 `query.key` 原生值（假值/缺失时返回 None）。
    pub fn truthy_value(&self, key: &str) -> Option<Value> {
        if let Some(v) = self.raw_body.get(key) {
            return js_value_truthy(v).then(|| v.clone());
        }
        self.get(key)
            .filter(|s| !s.is_empty())
            .map(|s| Value::String(s.to_string()))
    }

    /// 对应 JS `typeof query.key === 'string'` 的字符串读取（非字符串 JSON 值返回 None）。
    pub fn strict_string(&self, key: &str) -> Option<&str> {
        if let Some(v) = self.raw_body.get(key) {
            return match v {
                Value::String(s) => Some(s.as_str()),
                _ => None,
            };
        }
        self.get(key)
    }

    /// 对应 JS `query.key` 按字符串使用时的语义：
    /// `undefined`/`null`/`''` 返回 None，其余值按 `String(value)` 转换。
    pub fn option_string(&self, key: &str) -> Option<String> {
        if let Some(v) = self.raw_body.get(key) {
            return match v {
                Value::Null => None,
                Value::String(s) if s.is_empty() => None,
                other => Some(js_string(other)),
            };
        }
        self.get(key).filter(|s| !s.is_empty()).map(str::to_string)
    }

    /// 对应 JS `query.key == n`（宽松相等，保留 JSON body 原生类型）。
    pub fn js_loose_eq_int(&self, key: &str, n: f64) -> bool {
        if let Some(v) = self.raw_body.get(key) {
            return js_loose_eq_number(v, n);
        }
        self.get(key)
            .map(|s| js_number_from_str(s) == n)
            .unwrap_or(false)
    }

    /// 对应 `query.key || default`
    pub fn or(&self, key: &str, default: Value) -> Value {
        if let Some(v) = self.raw_body.get(key) {
            if js_value_truthy(v) {
                return v.clone();
            }
            return default;
        }
        self.truthy(key)
            .map(|s| Value::String(s.to_string()))
            .unwrap_or(default)
    }

    /// 对应 `query.keyFile`（express-fileupload 上传的文件对象；缺失时返回 None）。
    pub fn file(&self, key: &str) -> Option<&UploadFile> {
        self.files.get(key)
    }

    /// 用于字符串模板的 `query.key`（缺失时和 JS 一样得到 "undefined"）。
    pub fn js(&self, key: &str) -> String {
        self.get(key)
            .map(|s| s.to_string())
            .unwrap_or_else(|| "undefined".into())
    }
}

/// `Query::val` 用来表示“显式 JSON null”的内部标记；正常请求值不会包含 NUL 字符。
const EXPLICIT_NULL_SENTINEL: &str = "\u{0}__neteasy_explicit_null__\u{0}";

/// 把内部显式 null 标记递归还原成真正的 JSON `null`。
fn restore_explicit_nulls(v: Value) -> Value {
    match v {
        Value::String(s) if s == EXPLICIT_NULL_SENTINEL => Value::Null,
        Value::Array(a) => Value::Array(a.into_iter().map(restore_explicit_nulls).collect()),
        Value::Object(m) => Value::Object(
            m.into_iter()
                .map(|(k, v)| (k, restore_explicit_nulls(v)))
                .collect(),
        ),
        other => other,
    }
}

/// 由 `json!({...})` 字面量构造请求的 `data` 对象（保留插入顺序）。
///
/// 值为 `null` 的字段会被丢弃：对应 JS 里 `undefined` 在 `JSON.stringify` 时被省略
///（比如没传 `cursor` 参数时，请求里就不应该有这个字段）。
/// 但来自 `query.val` 的显式 JSON `null` 会保留为真正的 `null`。
pub fn obj(v: Value) -> Data {
    match v {
        Value::Object(m) => m
            .into_iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| (k, restore_explicit_nulls(v)))
            .collect(),
        _ => Data::new(),
    }
}

/// 与 [`obj`] 相同，但保留 `null`（上游显式写 `|| null` 时 JSON.stringify 会输出 null）。
pub fn data(v: Value) -> Data {
    match v {
        Value::Object(m) => m
            .into_iter()
            .map(|(k, v)| (k, restore_explicit_nulls(v)))
            .collect(),
        _ => Data::new(),
    }
}

/// 递归去掉对象里的 null 字段（模拟 JS 的 undefined 在 JSON.stringify 中被省略）。
/// `query.val` 产生的显式 JSON null 标记会还原成 null 并保留。
pub fn strip_null(v: Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_null(v)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(strip_null).collect()),
        Value::String(s) if s == EXPLICIT_NULL_SENTINEL => Value::Null,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn js_string_matches_js_to_string_for_json_values() {
        assert_eq!(js_string(&json!(null)), "null");
        assert_eq!(js_string(&json!(true)), "true");
        assert_eq!(js_string(&json!(false)), "false");
        assert_eq!(js_string(&json!(12)), "12");
        assert_eq!(js_string(&json!("x")), "x");
        assert_eq!(
            js_string(&json!([1, "a", null, [true, null], {"k": 1}])),
            "1,a,,true,,[object Object]"
        );
        assert_eq!(js_string(&json!({"a": 1})), "[object Object]");
    }

    #[test]
    fn js_loose_eq_number_handles_strings_arrays_and_booleans() {
        assert!(js_loose_eq_number(&json!(1), 1.0));
        assert!(js_loose_eq_number(&json!("01"), 1.0));
        assert!(js_loose_eq_number(&json!("1.0"), 1.0));
        assert!(js_loose_eq_number(&json!("+1"), 1.0));
        assert!(js_loose_eq_number(&json!("1e0"), 1.0));
        assert!(js_loose_eq_number(&json!(true), 1.0));
        assert!(js_loose_eq_number(&json!([1]), 1.0));
        assert!(js_loose_eq_number(&json!(["1"]), 1.0));
        assert!(!js_loose_eq_number(&json!(null), 1.0));
        assert!(!js_loose_eq_number(&json!(false), 1.0));
        assert!(!js_loose_eq_number(&json!("true"), 1.0));
        assert!(!js_loose_eq_number(&json!({"a": 1}), 1.0));
    }

    #[test]
    fn query_preserves_json_raw_values_and_truthiness() {
        let mut q = Query::default();
        q.raw_body.insert("obj".into(), json!({"a": 1}));
        q.raw_body.insert("nul".into(), Value::Null);
        q.params.insert("obj".into(), "[object Object]".into());
        q.params.insert("nul".into(), "null".into());
        q.params.insert("str".into(), "01".into());
        assert_eq!(q.value("obj"), Some(json!({"a": 1})));
        assert_eq!(q.value("nul"), Some(Value::Null));
        assert_eq!(q.truthy_value("nul"), None);
        assert_eq!(q.truthy_value("obj"), Some(json!({"a": 1})));
        assert_eq!(q.strict_string("nul"), None);
        assert_eq!(q.strict_string("str"), Some("01"));
        assert_eq!(q.option_string("nul"), None);
        assert!(q.js_loose_eq_int("str", 1.0));
        q.raw_body.insert("t".into(), json!(true));
        assert!(q.js_loose_eq_int("t", 1.0));
    }

    #[test]
    fn js_parse_int_handles_hex_and_invalid_hex_prefix() {
        assert_eq!(js_parse_int("0x10"), Some(16.0));
        assert_eq!(js_parse_int("  -0X1f!"), Some(-31.0));
        assert_eq!(js_parse_int("+0x0"), Some(0.0));
        // Node: parseInt("0x") / parseInt("0xg") 都是 NaN
        assert_eq!(js_parse_int("0x"), None);
        assert_eq!(js_parse_int("0xg"), None);
        assert_eq!(js_parse_int(" 12abc"), Some(12.0));
        assert_eq!(js_parse_int("abc"), None);
        // 超过 double 精度的数字按 JS Number 舍入
        assert_eq!(
            js_parse_int("99999999999999999999"),
            Some(100000000000000000000.0)
        );
        assert_eq!(js_parse_int("9007199254740993"), Some(9007199254740992.0));
        assert_eq!(js_number_to_string(9007199254740992.0), "9007199254740992");
    }

    #[test]
    fn js_number_formatting_matches_js_to_string_thresholds() {
        assert_eq!(js_number_to_string(1e19), "10000000000000000000");
        assert_eq!(js_number_to_string(1e20), "100000000000000000000");
        assert_eq!(js_number_to_string(1e21), "1e+21");
        assert_eq!(js_number_to_string(1.5e21), "1.5e+21");
        assert_eq!(js_number_to_string(1e-7), "1e-7");
        assert_eq!(js_number_to_string(1e-6), "0.000001");
        assert_eq!(
            js_number_to_string(1.2345678901234567e20),
            "123456789012345670000"
        );
        assert_eq!(js_number_to_string(-0.0), "0");
        assert_eq!(js_number_to_string(f64::NAN), "NaN");
        assert_eq!(js_number_to_string(f64::INFINITY), "Infinity");
        assert_eq!(js_json_number(f64::NAN), "null");
        assert_eq!(js_json_number(f64::INFINITY), "null");
        assert_eq!(js_json_number(-0.0), "0");
        assert_eq!(js_number_to_json(1e19), json!(10000000000000000000u64));
        assert_eq!(js_number_to_json(f64::NAN), Value::Null);
    }

    #[test]
    fn query_val_preserves_explicit_json_null_in_obj_data_and_strip_null() {
        let mut q = Query::default();
        q.raw_body.insert("explicit".into(), Value::Null);
        q.params.insert("plain".into(), "v".into());

        // obj：显式 null 保留，缺失字段省略
        let d = obj(json!({
            "explicit": q.val("explicit"),
            "missing": q.val("missing"),
            "nested": [q.val("explicit")],
        }));
        assert!(d.contains_key("explicit"));
        assert_eq!(d["explicit"], Value::Null);
        assert!(!d.contains_key("missing"));
        assert_eq!(d["nested"], json!([null]));

        let d2 = data(json!({ "explicit": q.val("explicit"), "missing": q.val("missing") }));
        assert_eq!(d2["explicit"], Value::Null);
        assert_eq!(d2["missing"], Value::Null);

        let v = strip_null(json!({
            "explicit": q.val("explicit"),
            "missing": q.val("missing"),
            "nested": { "explicit": q.val("explicit") },
        }));
        assert_eq!(v["explicit"], Value::Null);
        assert!(v.get("missing").is_none());
        assert_eq!(v["nested"]["explicit"], Value::Null);
    }

    #[test]
    fn js_number_value_and_json_parse_follow_native_conversions() {
        assert_eq!(js_number_value(&json!(null)), 0.0);
        assert_eq!(js_number_value(&json!(false)), 0.0);
        assert_eq!(js_number_value(&json!(true)), 1.0);
        assert_eq!(js_number_value(&json!("0x10")), 16.0);
        assert_eq!(js_number_value(&json!("")), 0.0);
        assert_eq!(js_number_value(&json!([])), 0.0);
        assert_eq!(js_number_value(&json!([1])), 1.0);
        assert!(js_number_value(&json!({"a": 1})).is_nan());
        assert!(js_number_value(&json!("abc")).is_nan());
        assert_eq!(
            js_json_parse_value(&json!("{\"a\":1}")),
            Some(json!({"a": 1}))
        );
        assert_eq!(js_json_parse_value(&json!([1])), Some(json!(1)));
        assert_eq!(js_json_parse_value(&json!([])), None);
        assert_eq!(js_json_parse_value(&json!({"a": 1})), None);
    }

    #[test]
    fn js_add_matches_js_plus_semantics() {
        assert_eq!(
            js_add(Some(&json!("R_SO_4_")), Some(&json!(123))),
            json!("R_SO_4_123")
        );
        assert_eq!(
            js_add(Some(&json!("R_SO_4_")), Some(&json!(null))),
            json!("R_SO_4_null")
        );
        assert_eq!(js_add(None, Some(&json!(123))), Value::Null);
        assert_eq!(js_add(None, None), Value::Null);
        assert_eq!(js_add(None, Some(&json!("123"))), json!("undefined123"));
        assert_eq!(js_add(Some(&json!("R_")), None), json!("R_undefined"));
        assert_eq!(js_add(Some(&json!(null)), Some(&json!(true))), json!(1));
        assert_eq!(js_add(Some(&json!([])), Some(&json!(1))), json!("1"));
        assert_eq!(
            js_add(Some(&json!({"a": 1})), Some(&json!(1))),
            json!("[object Object]1")
        );
    }

    #[test]
    fn cookie_roundtrip_keeps_equals_in_value() {
        let c = cookie_to_json("MUSIC_U=abc==; __csrf=xyz; bad;=nope");
        assert_eq!(c.get("MUSIC_U").unwrap(), "abc==");
        assert_eq!(c.get("__csrf").unwrap(), "xyz");
        assert_eq!(c.len(), 2);
        assert_eq!(cookie_obj_to_string(&c), "MUSIC_U=abc%3D%3D; __csrf=xyz");
    }

    #[test]
    fn encode_matches_js_encode_uri_component() {
        assert_eq!(
            encode_uri_component("a b/中!*'()~-_."),
            "a%20b%2F%E4%B8%AD!*'()~-_."
        );
    }

    #[test]
    fn device_id_shape() {
        let d = generate_device_id();
        assert_eq!(d.len(), 52);
        assert!(d
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase()));
    }

    #[test]
    fn china_ip_ranges_load_with_bom_and_comments() {
        let r = parse_ip_ranges("\u{feff}1.2.4.0/24\n# 注释\n\nbad\n10.0.0.0/33\n1.8.0.0/14\n");
        assert_eq!(r.len(), 2);
        assert_eq!(
            (r[0].start, r[0].count),
            (u32::from(std::net::Ipv4Addr::new(1, 2, 4, 0)), 256)
        );
        // /14 → 2^18 个地址
        assert_eq!(r[1].count, 1 << 18);
    }

    #[test]
    fn bundled_range_file_is_usable() {
        let (ranges, total) = china_ip_ranges();
        assert!(ranges.len() > 4000, "解析出的 IP 段太少: {}", ranges.len());
        assert!(*total > 200_000_000);
    }

    #[test]
    fn random_chinese_ip_falls_inside_a_known_range() {
        let (ranges, _) = china_ip_ranges();
        for _ in 0..200 {
            let ip: std::net::Ipv4Addr = generate_random_chinese_ip().parse().expect("valid ipv4");
            let n = u32::from(ip) as u64;
            assert!(
                ranges
                    .iter()
                    .any(|r| n >= r.start as u64 && n < r.start as u64 + r.count),
                "{ip} 不在任何中国 IP 段内"
            );
        }
    }

    #[test]
    fn obj_drops_null_fields_like_js_undefined() {
        let d = obj(json!({ "id": "1", "cursor": Option::<Value>::None, "refresh": false }));
        assert_eq!(Value::Object(d), json!({ "id": "1", "refresh": false }));
    }

    #[test]
    fn to_boolean_semantics() {
        assert!(to_boolean(&Value::String("true".into())));
        assert!(to_boolean(&Value::String("1".into())));
        assert!(!to_boolean(&Value::String("false".into())));
        // JS: `val === 'true' || val == '1'`；字符串与字符串是字面比较，
        // 而数组走 ToPrimitive 后 `[1] == '1'` 为 true。
        assert!(!to_boolean(&json!("01")));
        assert!(!to_boolean(&json!("1e0")));
        assert!(!to_boolean(&json!(" 1 ")));
        assert!(to_boolean(&json!(1)));
        assert!(to_boolean(&json!([1])));
        assert!(!to_boolean(&json!([1, 2])));
        assert_eq!(to_boolean_value(&json!("")), json!(""));
    }

    #[test]
    fn js_number_normalization_rounds_large_integers_and_integral_floats() {
        let mut v = json!({
            "small": 347230,
            "big": 109951166108734873i64,
            "float_int": 1.0,
            "float": 1.5,
            "nested": [109951166108734873i64],
        });
        js_normalize_json(&mut v);
        assert_eq!(v["small"], json!(347230));
        assert_eq!(v["big"], json!(109951166108734880i64));
        assert_eq!(v["float_int"], json!(1));
        assert_eq!(v["float"], json!(1.5));
        assert_eq!(v["nested"][0], json!(109951166108734880i64));
    }

    #[test]
    fn query_preserves_native_json_body_types_for_truthiness_and_values() {
        let mut q = Query::default();
        q.params.insert("false_val".into(), "false".into());
        q.params.insert("zero".into(), "0".into());
        q.params.insert("arr".into(), "[1]".into());
        q.raw_body.insert("false_val".into(), json!(false));
        q.raw_body.insert("zero".into(), json!(0));
        q.raw_body.insert("arr".into(), json!([1]));
        assert_eq!(q.truthy("false_val"), None);
        assert_eq!(q.truthy("zero"), None);
        assert_eq!(q.truthy("arr"), Some("[1]"));
        assert_eq!(q.or("false_val", json!(7)), json!(7));
        assert_eq!(q.or("zero", json!(7)), json!(7));
        assert_eq!(q.or("arr", json!(7)), json!([1]));
        assert_eq!(q.val("arr"), Some(json!([1])));
        // GET/表单参数仍是字符串
        assert_eq!(q.val("missing"), None);
        let mut plain = Query::default();
        plain.params.insert("id".into(), "123".into());
        assert_eq!(plain.val("id"), Some(json!("123")));
    }
}
