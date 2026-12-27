//! 对应 NeteaseCloudMusicApi 的 `util/anticheat/`：易盾 checkToken（web r=1 / Android r=5）
//! 以及反作弊 token 的全局缓存。
use crate::util::crypto;
use crate::util::index::{encode_uri_component, now_ms};
use crate::util::request::Answer;
use base64::{engine::general_purpose::STANDARD, Engine};
use md5::{Digest, Md5};
use num_bigint::BigUint;
use rand::RngCore;
use serde_json::{json, Map, Value};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const XOR_KEY: &[u8; 6] = &[31, 125, 0xf4, 60, 32, 0x30];
const WEB_SALT_NONCE: &str = "dAWsBhCqtOaNLLJ25hBzWbqWXwiK99Wd";
const ANDROID_SALT_NONCE: &[u8] = b"7pNRBg3m2HgFFIuxSjcxnlGvyRGAnrBY";
const ANDROID_SALT_SIGN: &str = "mvcgwOjB5yIpKyKGbqbmp7w3PBjknDGx";
const WEB_R_VERSION: i64 = 1;
const ANDROID_R_VERSION: i64 = 5;
const DT_TTL_MS: u64 = 20 * 3600 * 1000;
const DUN_DOMAIN: &str = "https://ac.dun.163.com";
#[cfg_attr(test, allow(dead_code))]
const ANDROID_MINT_RETRY_MS: u64 = 60 * 1000;
const RB: &[u8] = b"NiYht0P.fcLyE8RH2dZXj1GCMFpWqvlAQT/4sw7amebBk6nUxKIJr5zuOV+SogD9";
const PAD: char = '3';
const SALT: &str = "77c41e1486ec4773a35957f68abc7e33";
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36";
const UA_SUFFIX: &str = "5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36";
const ANDROID_PRODUCT_NUMBER: &str = "YD00000558929251";
const ANDROID_RSA_KEY: &str = "MIGJAoGBALS9WZIVxbYuTv0Z7PU4D3s8Fv6AXi/MbKiNOCeAX36pEMYImFp4AZI0Ix3WSdiabr8NbwmAtM9FVLt1my8c59vjB1Ct7KVia9AkkeEgcIA6fKx09aWAU6sgJTOl4W/fgv0uJmmZkqJd7pG4355K7XEgrbOu/C0l+Vb8AB91P/6zAgMBAAE=";

fn md5_bytes(parts: &[&[u8]]) -> Vec<u8> {
    let mut h = Md5::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().to_vec()
}

fn i8w(v: i32) -> i8 {
    v as i8
}

fn spread(n: i32) -> i32 {
    ((n & 8) << 3) | ((n & 4) << 2) | ((n & 2) << 1) | (n & 1)
}

fn u64be(v: u64) -> [u8; 8] {
    v.to_be_bytes()
}

fn interleave(ts8: &[u8; 8], uuid8: &[u8; 8]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for k in 0..8 {
        out[2 * k] =
            (((spread((ts8[k] >> 4) as i32) << 1) | spread((uuid8[k] >> 4) as i32)) & 0xff) as u8;
        out[2 * k + 1] = (((spread(ts8[k] as i32) << 1) | spread(uuid8[k] as i32)) & 0xff) as u8;
    }
    out
}

pub fn web_nonce(ts_ms: u64, uuid: &[u8; 8]) -> String {
    let payload = interleave(&u64be(ts_ms), uuid);
    let hex_payload = hex::encode(payload);
    let digest = md5_bytes(&[hex_payload.as_bytes(), WEB_SALT_NONCE.as_bytes()]);
    let mut out = digest[..8].to_vec();
    out.extend_from_slice(&payload);
    STANDARD.encode(out)
}

pub fn android_nonce(ts_ms: u64, uuid: &[u8; 8]) -> String {
    let payload = interleave(&u64be(ts_ms), uuid);
    let digest = md5_bytes(&[&payload, ANDROID_SALT_NONCE]);
    let mut out = digest[..8].to_vec();
    out.extend_from_slice(&payload);
    STANDARD.encode(out)
}

pub fn android_sign(dt: &str, nonce_b64: &str, r: i64) -> String {
    let text = format!("{r}{dt}{nonce_b64}");
    let digest = md5_bytes(&[text.as_bytes(), ANDROID_SALT_SIGN.as_bytes()]);
    STANDARD.encode(digest)
}

pub fn xor_encrypt(plain: &[u8]) -> String {
    let out: Vec<u8> = plain
        .iter()
        .enumerate()
        .map(|(i, b)| 0u8.wrapping_sub(XOR_KEY[i % XOR_KEY.len()] ^ b))
        .collect();
    hex::encode(out)
}

pub fn xor_decrypt(encoded: &str) -> Result<String, String> {
    let buf = hex::decode(encoded).map_err(|e| e.to_string())?;
    let out: Vec<u8> = buf
        .iter()
        .enumerate()
        .map(|(i, b)| 0u8.wrapping_sub(*b) ^ XOR_KEY[i % XOR_KEY.len()])
        .collect();
    String::from_utf8(out).map_err(|e| e.to_string())
}

fn random8() -> [u8; 8] {
    let mut b = [0u8; 8];
    rand::thread_rng().fill_bytes(&mut b);
    b
}

pub fn build_android_token_with(dt: &str, ts_ms: u64, uuid: &[u8; 8], with_sig: bool) -> String {
    let b = android_nonce(ts_ms, uuid);
    let mut payload = Map::new();
    payload.insert("r".into(), json!(ANDROID_R_VERSION));
    payload.insert("d".into(), json!(dt));
    payload.insert("b".into(), json!(b));
    if with_sig {
        payload.insert(
            "t".into(),
            json!(android_sign(
                dt,
                payload["b"].as_str().unwrap_or(""),
                ANDROID_R_VERSION
            )),
        );
    }
    let text = serde_json::to_string(&Value::Object(payload)).unwrap_or_default();
    xor_encrypt(text.as_bytes())
}

pub fn build_android_token(dt: &str) -> String {
    build_android_token_with(dt, now_ms() as u64, &random8(), true)
}

pub fn build_web_token_with(did: &str, ts_ms: u64, uuid: &[u8; 8]) -> String {
    let b = web_nonce(ts_ms, uuid);
    let text = json!({ "r": WEB_R_VERSION, "d": did, "b": b }).to_string();
    xor_encrypt(text.as_bytes())
}

pub fn build_web_token(did: &str) -> String {
    build_web_token_with(did, now_ms() as u64, &random8())
}

fn parse_der_ints(der: &[u8]) -> Result<(BigUint, BigUint), String> {
    fn read_len(b: &[u8], pos: &mut usize) -> Result<usize, String> {
        if *pos >= b.len() {
            return Err("der eof".into());
        }
        let first = b[*pos];
        *pos += 1;
        if first & 0x80 == 0 {
            return Ok(first as usize);
        }
        let n = (first & 0x7f) as usize;
        let mut len = 0usize;
        for _ in 0..n {
            if *pos >= b.len() {
                return Err("der eof".into());
            }
            len = (len << 8) | b[*pos] as usize;
            *pos += 1;
        }
        Ok(len)
    }
    let mut pos = 0usize;
    if der.get(pos) != Some(&0x30) {
        return Err("der sequence".into());
    }
    pos += 1;
    let _ = read_len(der, &mut pos)?;
    let mut nums = Vec::new();
    for _ in 0..2 {
        if der.get(pos) != Some(&0x02) {
            return Err("der integer".into());
        }
        pos += 1;
        let len = read_len(der, &mut pos)?;
        if pos + len > der.len() {
            return Err("der integer len".into());
        }
        let bytes = &der[pos..pos + len];
        nums.push(BigUint::from_bytes_be(bytes));
        pos += len;
    }
    Ok((nums[0].clone(), nums[1].clone()))
}

fn rsa_pkcs1_encrypt(der_b64: &str, msg: &[u8]) -> Result<Vec<u8>, String> {
    let der = STANDARD.decode(der_b64).map_err(|e| e.to_string())?;
    let (n, e) = parse_der_ints(&der)?;
    let k = (n.bits() as usize).div_ceil(8);
    if k < msg.len() + 11 {
        return Err("rsa message too long".into());
    }
    let ps_len = k - msg.len() - 3;
    let mut em = Vec::with_capacity(k);
    em.push(0x00);
    em.push(0x02);
    let mut rng = rand::thread_rng();
    for _ in 0..ps_len {
        let mut b = 0u8;
        while b == 0 {
            b = (rng.next_u32() & 0xff) as u8;
        }
        em.push(b);
    }
    em.push(0x00);
    em.extend_from_slice(msg);
    let m = BigUint::from_bytes_be(&em);
    let c = m.modpow(&e, &n);
    let cb = c.to_bytes_be();
    let mut out = vec![0u8; k.saturating_sub(cb.len())];
    out.extend_from_slice(&cb);
    Ok(out)
}

async fn post_form(
    url: &str,
    body: &str,
    headers: &[(&str, &str)],
) -> Result<(u16, String), String> {
    let client = reqwest::Client::builder()
        .http1_only()
        // 上游用原生 https.request，不自动跟随重定向。
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let mut rb = client.post(url).body(body.to_string());
    for (k, v) in headers {
        rb = rb.header(*k, *v);
    }
    let res = rb.send().await.map_err(|e| e.to_string())?;
    let status = res.status().as_u16();
    let bytes = res.bytes().await.map_err(|e| e.to_string())?;
    Ok((status, String::from_utf8_lossy(&bytes).into_owned()))
}

fn build_report() -> Value {
    let mut rng = rand::thread_rng();
    let mut r4 = [0u8; 16];
    let mut rd = [0u8; 16];
    rng.fill_bytes(&mut r4);
    rng.fill_bytes(&mut rd);
    let mut m = Map::new();
    m.insert("0".into(), json!("200"));
    m.insert("4".into(), json!(hex::encode(r4)));
    m.insert("5".into(), json!((now_ms() as u64 / 1000).to_string()));
    m.insert("9".into(), json!(ANDROID_PRODUCT_NUMBER));
    m.insert("d".into(), json!(hex::encode(rd)));
    m.insert("t".into(), json!(ANDROID_R_VERSION));
    Value::Object(m)
}

pub async fn mint_android_dt() -> Result<String, String> {
    let plain = serde_json::to_string(&build_report()).unwrap_or_default();
    let mut key = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut key);
    let rdata = crypto::aes_ecb_encrypt(&key, plain.as_bytes()).map_err(|e| e.to_string())?;
    let rk = rsa_pkcs1_encrypt(ANDROID_RSA_KEY, &key)?;
    let obj = json!({
        "rdata": STANDARD.encode(rdata),
        "rk": STANDARD.encode(rk),
    });
    let body = format!("d={}", encode_uri_component(&obj.to_string()));
    let headers = [
        ("Content-Type", "application/x-www-form-urlencoded"),
        ("User-Agent", "okhttp/3.12.13"),
    ];
    let (status, text) = post_form(&format!("{DUN_DOMAIN}/v2/m/d"), &body, &headers).await?;
    if status != 200 {
        let head: String = text.chars().take(200).collect();
        return Err(format!("android dt http {status}: {head}"));
    }
    let data: Value = serde_json::from_str(&text).map_err(|e| format!("android dt json: {e}"))?;
    let dt = data
        .pointer("/result/dt")
        .and_then(Value::as_str)
        .unwrap_or("");
    if dt.is_empty() {
        let head: String = text.chars().take(200).collect();
        return Err(format!("android dt: response has no dt ({head})"));
    }
    Ok(dt.to_string())
}

// ------------------------------------------------------------- Web r=1 cipher

pub const WEBR1_TEMPLATE: &[i32] = &[
    3, 36, 0, 8, 57, 52, 51, 52, 50, 99, 51, 100, 0, 7, 0, 0, 3, 32, 0, 8, 101, 49, 51, 52, 56, 55,
    101, 98, 3, 34, 0, 8, 50, 48, 51, 52, 51, 100, 101, 50, 0, 1, 0, 14, 50, 46, 55, 46, 53, 95,
    54, 48, 50, 97, 53, 97, 100, 55, 0, 0, 0, 3, 50, 48, 48, 0, 9, 0, 16, 89, 68, 48, 48, 48, 48,
    48, 53, 53, 56, 57, 50, 57, 50, 53, 49, 0, 4, 0, 32, 53, 102, 102, 102, 97, 50, 55, 97, 55, 99,
    50, 49, 52, 102, 100, 101, 57, 50, 100, 49, 55, 99, 102, 100, 51, 100, 97, 100, 98, 48, 49, 52,
    0, 6, 0, 1, 1, 0, 5, 0, 4, 107, 27, -35, -1, 0, 8, 0, 0, 0, -18, 0, 0, 0, -31, 0, 1, 2, 0, -14,
    0, 8, 3, 32, 2, 88, 3, 32, 2, 88, 0, -54, 0, 1, 24, 0, -40, 0, 16, 119, 106, 6, 3, -94, -75,
    41, -75, -75, -2, -30, -8, -6, -118, 47, -57, 0, -24, 0, 8, 78, 101, 116, 115, 99, 97, 112,
    101, 0, -42, 0, 7, 117, 110, 107, 110, 111, 119, 110, 0, -27, 0, 1, 2, 0, -53, 0, 1, 1, 0, -23,
    0, 103, 53, 46, 48, 32, 40, 87, 105, 110, 100, 111, 119, 115, 32, 78, 84, 32, 49, 48, 46, 48,
    59, 32, 87, 105, 110, 54, 52, 59, 32, 120, 54, 52, 41, 32, 65, 112, 112, 108, 101, 87, 101, 98,
    75, 105, 116, 47, 53, 51, 55, 46, 51, 54, 32, 40, 75, 72, 84, 77, 76, 44, 32, 108, 105, 107,
    101, 32, 71, 101, 99, 107, 111, 41, 32, 67, 104, 114, 111, 109, 101, 47, 49, 51, 49, 46, 48,
    46, 48, 46, 48, 32, 83, 97, 102, 97, 114, 105, 47, 53, 51, 55, 46, 51, 54, 0, -22, 0, 8, 122,
    104, 45, 67, 78, 44, 122, 104, 0, -47, 0, 1, 1, 0, -26, 0, 7, 77, 111, 122, 105, 108, 108, 97,
    0, -55, 0, 5, 122, 104, 45, 67, 78, 0, -45, 0, 1, 2, 0, -49, 0, 1, 1, 1, 71, 0, 0, 0, -19, 0,
    0, 0, -25, 0, 0, 0, -38, 0, 1, 2, 0, -48, 0, 1, 1, 0, -56, 0, 111, 77, 111, 122, 105, 108, 108,
    97, 47, 53, 46, 48, 32, 40, 87, 105, 110, 100, 111, 119, 115, 32, 78, 84, 32, 49, 48, 46, 48,
    59, 32, 87, 105, 110, 54, 52, 59, 32, 120, 54, 52, 41, 32, 65, 112, 112, 108, 101, 87, 101, 98,
    75, 105, 116, 47, 53, 51, 55, 46, 51, 54, 32, 40, 75, 72, 84, 77, 76, 44, 32, 108, 105, 107,
    101, 32, 71, 101, 99, 107, 111, 41, 32, 67, 104, 114, 111, 109, 101, 47, 49, 51, 49, 46, 48,
    46, 48, 46, 48, 32, 83, 97, 102, 97, 114, 105, 47, 53, 51, 55, 46, 51, 54, 0, -28, 0, 1, 1, 0,
    -20, 0, 0, 0, -35, 0, 1, 1, 0, -13, 0, 1, 4, 0, -41, 0, 16, -112, -99, 18, -51, 108, -41, 56,
    -57, -114, 112, -53, -13, 71, 6, -9, 27, 0, -50, 0, 1, 20, 0, -17, 0, 10, 67, 83, 83, 49, 67,
    111, 109, 112, 97, 116, 0, -44, 0, 0, 0, -21, 0, 0, 0, -46, 0, 1, 2, 0, -34, 0, 1, 2, 0, -33,
    0, 1, 2, 0, -43, 0, 5, 87, 105, 110, 51, 50, 1, -110, 0, 0, 1, -111, 0, 1, 1, 1, -109, 0, 1, 0,
    1, -62, 0, 1, 7, 1, -61, 0, 1, 1, 1, -108, 0, 1, 0,
];

pub const YC: &[i8] = &[
    67, -110, -31, 34, 71, -86, 80, 113, -67, 59, -4, 105, 126, 122, -121, 30, 83, 51, 7, -128, 13,
    -71, 74, 9, 5, -126, 76, -90, 29, 95, 62, -30, -29, -23, -125, -122, 86, -6, -25, 117, -34,
    -20, 19, -117, 2, 53, -19, 60, 124, 43, 24, 41, -70, -109, -54, -87, -2, -14, -48, -57, -97,
    -124, 88, 15, -22, 97, 18, -27, 107, -10, 40, -17, -100, 120, 11, 94, -116, -93, 110, -98,
    -123, 72, -89, -35, 70, 54, 77, 16, 108, 46, 39, -46, 27, -43, 21, -60, 103, 102, -1, 78, 66,
    31, 6, -38, -115, 92, -21, 35, 119, 52, 85, 32, -41, -81, -83, -120, -77, 79, -118, 47, -107,
    109, 14, 100, -36, -94, 116, 63, 12, 90, 58, 45, 104, 10, -5, -111, -24, -28, -44, -9, 33, -37,
    -106, 61, 22, -82, -11, -55, -114, -108, -39, -26, 56, -112, 57, -69, 23, 99, -32, 98, -113,
    -56, 49, -33, -13, -51, -73, -76, 112, -78, 111, -52, -66, -80, 81, -79, -58, 4, 1, -68, -101,
    121, -65, -47, -84, -103, -75, 38, -104, 37, -91, 73, -105, 55, 69, -18, 28, 125, -96, -74,
    -40, 64, 123, 87, -53, -42, 65, -102, 44, 101, 3, -8, -64, 8, -7, 17, 50, -119, 91, -92, 96,
    -95, 0, 106, 26, 68, -88, -62, 84, -127, 127, -45, -16, -50, -61, 25, 118, 42, 115, 93, 82,
    -99, 75, 20, -59, -3, 36, -63, 89, -12, 48, -49, -85, -72, 114, -15,
];

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    let mut c = 0xffff_ffffu32;
    for b in data {
        c = (c >> 8) ^ table[((c ^ (*b as u32)) & 0xff) as usize];
    }
    c ^ 0xffff_ffff
}

fn zc(arr: &[i8], k: i32) -> Vec<i8> {
    let mut b = i8w(k);
    arr.iter()
        .map(|x| {
            let r = x ^ b;
            b = b.wrapping_sub(1);
            r
        })
        .collect()
}

fn zb(arr: &[i8], k: i32) -> Vec<i8> {
    let mut b = i8w(k);
    arr.iter()
        .map(|x| {
            let r = x.wrapping_add(b);
            b = b.wrapping_add(1);
            r
        })
        .collect()
}

fn dc(arr: &[i8], k: i32) -> Vec<i8> {
    let mut b = i8w(k);
    arr.iter()
        .map(|x| {
            let r = x.wrapping_add(b);
            b = b.wrapping_sub(1);
            r
        })
        .collect()
}

fn ad(arr: &[i8]) -> Vec<i8> {
    let a = zc(arr, 91);
    let b = dc(&a, -127);
    let c = zb(&b, 108);
    zb(&c, -51)
}

fn ib(arr: &[i8]) -> Vec<i8> {
    if arr.is_empty() {
        return vec![0; 10];
    }
    if arr.len() >= 64 {
        return arr[..64].to_vec();
    }
    (0..64).map(|i| arr[i % arr.len()]).collect()
}

fn fb(a: &[i8], b: &[i8]) -> Vec<i8> {
    if a.len() != b.len() {
        return Vec::new();
    }
    a.iter().zip(b).map(|(x, y)| x ^ y).collect()
}

fn yb(arr: &[i8]) -> Vec<i8> {
    arr.iter().map(|x| YC[(*x as u8) as usize]).collect()
}

fn u32be(value: u32) -> Vec<i8> {
    value.to_be_bytes().iter().map(|b| *b as i8).collect()
}

fn aa(s: &str) -> Vec<i8> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = if bytes[i + 1].is_ascii_digit() {
                bytes[i + 1] - b'0'
            } else {
                (bytes[i + 1] | 0x20) - b'a' + 10
            };
            let lo = if bytes[i + 2].is_ascii_digit() {
                bytes[i + 2] - b'0'
            } else {
                (bytes[i + 2] | 0x20) - b'a' + 10
            };
            out.push((hi * 16 + lo) as i8);
            i += 3;
        } else {
            out.push(bytes[i] as i8);
            i += 1;
        }
    }
    out
}

fn sb(bytes: &[i8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u8;
        let b1 = if chunk.len() > 1 { chunk[1] as u8 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u8 } else { 0 };
        out.push(RB[((b0 >> 2) & 63) as usize] as char);
        out.push(RB[(((b0 << 4) & 48) | ((b1 >> 4) & 15)) as usize] as char);
        if chunk.len() > 1 {
            out.push(RB[(((b1 << 2) & 60) | ((b2 >> 6) & 3)) as usize] as char);
        } else {
            out.push(PAD);
        }
        if chunk.len() > 2 {
            out.push(RB[(b2 & 63) as usize] as char);
        } else {
            out.push(PAD);
        }
    }
    out
}

pub fn encrypt_web_body(payload: &[u8], rand4: &[i8]) -> String {
    let crc = crc32(payload);
    let mut d: Vec<i8> = payload.iter().map(|b| *b as i8).collect();
    d.extend_from_slice(
        format!("{crc:08x}")
            .as_bytes()
            .iter()
            .map(|b| *b as i8)
            .collect::<Vec<_>>()
            .as_slice(),
    );
    let c0 = ib(&aa(SALT));
    let c = fb(&c0, &ib(rand4));
    let mut e = ib(&c);
    let p = d.len();
    let pad = if p % 64 <= 60 {
        64 - (p % 64) - 4
    } else {
        128 - (p % 64) - 4
    };
    let mut dd = d;
    dd.resize(dd.len() + pad, 0);
    dd.extend(u32be(p as u32));
    let mut out = rand4.to_vec();
    for block in dd.chunks(64) {
        let mut m = ad(block);
        m = fb(&m, &c);
        let h: Vec<i8> = m
            .iter()
            .enumerate()
            .map(|(q, x)| x.wrapping_add(e[q % e.len()]))
            .collect();
        m = fb(&h, &e);
        e = yb(&m);
        e = yb(&e);
        out.extend(e.clone());
    }
    sb(&out)
}

pub fn fresh_web_payload() -> Result<Vec<u8>, String> {
    let mut fields: Vec<(u8, u8, Vec<u8>)> = Vec::new();
    let bytes: Vec<u8> = WEBR1_TEMPLATE.iter().map(|v| (*v & 0xff) as u8).collect();
    let mut i = 0usize;
    while i + 4 <= bytes.len() {
        let tag = bytes[i];
        let id = bytes[i + 1];
        let len = ((bytes[i + 2] as usize) << 8) | bytes[i + 3] as usize;
        if i + 4 + len > bytes.len() {
            return Err("template TLV trailing bytes".into());
        }
        fields.push((tag, id, bytes[i + 4..i + 4 + len].to_vec()));
        i += 4 + len;
    }
    if i != bytes.len() {
        return Err("template TLV trailing bytes".into());
    }
    let now = (now_ms() as u64 / 1000) as u32;
    let mut rnd_raw = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut rnd_raw);
    let rnd = hex::encode(rnd_raw);
    let mut out = Vec::with_capacity(627);
    for (tag, id, mut value) in fields {
        if tag == 0 {
            if id == 0x05 && value.len() == 4 {
                value = now.to_be_bytes().to_vec();
            } else if id == 0x04 && value.len() == 32 {
                value = rnd.as_bytes().to_vec();
            } else if id == 0xc8 {
                value = UA.as_bytes().to_vec();
            } else if id == 0xe9 {
                value = UA_SUFFIX.as_bytes().to_vec();
            } else if id == 0xd5 {
                value = b"Win32".to_vec();
            }
        }
        out.push(tag);
        out.push(id);
        out.push(((value.len() >> 8) & 0xff) as u8);
        out.push((value.len() & 0xff) as u8);
        out.extend(value);
    }
    if out.len() != 627 {
        return Err(format!(
            "v3/d payload must stay 627 bytes, got {}",
            out.len()
        ));
    }
    Ok(out)
}

fn urlencode_ascii(s: &str) -> String {
    let mut out = String::new();
    for &byte in s.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub async fn mint_web_d() -> Result<String, String> {
    let payload = fresh_web_payload()?;
    let mut rand4_raw = [0u8; 4];
    rand::thread_rng().fill_bytes(&mut rand4_raw);
    let rand4: Vec<i8> = rand4_raw.iter().map(|b| *b as i8).collect();
    let encrypted = encrypt_web_body(&payload, &rand4);
    let form = format!("d={}", urlencode_ascii(&encrypted));
    let headers = [
        ("User-Agent", UA),
        (
            "sec-ch-ua",
            "\"Google Chrome\";v=\"149\", \"Chromium\";v=\"149\", \"Not)A;Brand\";v=\"24\"",
        ),
        ("sec-ch-ua-mobile", "?0"),
        ("sec-ch-ua-platform", "\"Windows\""),
        ("Accept", "*/*"),
        ("Accept-Language", "zh-CN,zh;q=0.9"),
        ("Content-Type", "application/x-www-form-urlencoded"),
        ("Origin", "https://music.163.com"),
        ("Referer", "https://music.163.com/"),
        ("Sec-Fetch-Dest", "empty"),
        ("Sec-Fetch-Mode", "cors"),
        ("Sec-Fetch-Site", "same-site"),
        ("Connection", "close"),
    ];
    let (status, text) = post_form(
        &format!("{DUN_DOMAIN}/v3/d?v=602a5ad7&cb=__wmjsonp_webr1"),
        &form,
        &headers,
    )
    .await?;
    if status != 200 {
        let head: String = text.chars().take(200).collect();
        return Err(format!("web d http {status}: {head}"));
    }
    let Some(start) = text.find('[') else {
        return Err("web d: no JSONP array in response".into());
    };
    let Some(end) = text.rfind(']') else {
        return Err("web d: no JSONP array in response".into());
    };
    if end <= start {
        return Err("web d: no JSONP array in response".into());
    }
    let array: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("web d json: {e}"))?;
    let arr = array.as_array().cloned().unwrap_or_default();
    if arr.first().and_then(Value::as_i64) != Some(200) {
        let head: String = text.chars().take(200).collect();
        return Err(format!("web d server: {head}"));
    }
    let d = arr.get(3).and_then(Value::as_str).unwrap_or("");
    if d.is_empty() {
        return Err("web d: response has no d".into());
    }
    Ok(d.to_string())
}

// ------------------------------------------------------------- global cache

static ANDROID_CACHE: OnceLock<Mutex<Option<(String, u64)>>> = OnceLock::new();
static WEB_CACHE: OnceLock<Mutex<Option<(String, u64)>>> = OnceLock::new();
type DtMintResult = Result<String, String>;
type DtWatch = tokio::sync::watch::Receiver<Option<DtMintResult>>;
static ANDROID_INFLIGHT: OnceLock<Mutex<Option<DtWatch>>> = OnceLock::new();
static WEB_INFLIGHT: OnceLock<Mutex<Option<DtWatch>>> = OnceLock::new();
static RANDOM_PLACEHOLDER: OnceLock<String> = OnceLock::new();
#[cfg_attr(test, allow(dead_code))]
static LAST_ANDROID_FAIL: OnceLock<Mutex<u64>> = OnceLock::new();

enum MintRole {
    Leader(tokio::sync::watch::Sender<Option<DtMintResult>>),
    Follower(DtWatch),
}

fn claim_inflight(slot: &OnceLock<Mutex<Option<DtWatch>>>) -> MintRole {
    let mu = slot.get_or_init(|| Mutex::new(None));
    let mut guard = mu.lock().unwrap_or_else(|e| e.into_inner());
    match guard.as_ref() {
        Some(rx) => MintRole::Follower(rx.clone()),
        None => {
            let (tx, rx) = tokio::sync::watch::channel(None);
            *guard = Some(rx);
            MintRole::Leader(tx)
        }
    }
}

async fn wait_inflight(mut rx: DtWatch) -> DtMintResult {
    loop {
        if let Some(result) = rx.borrow_and_update().clone() {
            return result;
        }
        if rx.changed().await.is_err() {
            return Err("anticheat mint task cancelled".into());
        }
    }
}

fn finish_inflight(slot: &OnceLock<Mutex<Option<DtWatch>>>) {
    if let Some(mu) = slot.get() {
        *mu.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

struct InflightGuard(&'static OnceLock<Mutex<Option<DtWatch>>>);

impl Drop for InflightGuard {
    fn drop(&mut self) {
        finish_inflight(self.0);
    }
}

pub async fn get_android_dt(force: bool) -> Result<String, String> {
    let cache = ANDROID_CACHE.get_or_init(|| Mutex::new(None));
    if force {
        *cache.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    if let Some((dt, ts)) = cache.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        if now_ms() as u64 - ts < DT_TTL_MS {
            return Ok(dt);
        }
    }
    match claim_inflight(&ANDROID_INFLIGHT) {
        MintRole::Follower(rx) => wait_inflight(rx).await,
        MintRole::Leader(tx) => {
            // 对应上游共享 Promise：铸造放在独立任务里，首个调用方断开也不会取消，
            // 等待者仍能拿到结果，成功结果也照常写入缓存。
            let rx = tx.subscribe();
            tokio::spawn(async move {
                let _guard = InflightGuard(&ANDROID_INFLIGHT);
                let res = mint_android_dt().await;
                if let Ok(dt) = &res {
                    *cache.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((dt.clone(), now_ms() as u64));
                }
                let _ = tx.send(Some(res));
            });
            wait_inflight(rx).await
        }
    }
}

pub async fn get_web_d(force: bool) -> Result<String, String> {
    let cache = WEB_CACHE.get_or_init(|| Mutex::new(None));
    if force {
        *cache.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    if let Some((d, ts)) = cache.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        if now_ms() as u64 - ts < DT_TTL_MS {
            return Ok(d);
        }
    }
    match claim_inflight(&WEB_INFLIGHT) {
        MintRole::Follower(rx) => wait_inflight(rx).await,
        MintRole::Leader(tx) => {
            let rx = tx.subscribe();
            tokio::spawn(async move {
                let _guard = InflightGuard(&WEB_INFLIGHT);
                let res = mint_web_d().await;
                if let Ok(d) = &res {
                    *cache.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some((d.clone(), now_ms() as u64));
                }
                let _ = tx.send(Some(res));
            });
            wait_inflight(rx).await
        }
    }
}

pub fn invalidate_android_cache() {
    if let Some(c) = ANDROID_CACHE.get() {
        *c.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub fn invalidate_web_cache() {
    if let Some(c) = WEB_CACHE.get() {
        *c.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

fn random_placeholder() -> &'static str {
    RANDOM_PLACEHOLDER.get_or_init(|| {
        let mut b = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut b);
        hex::encode(b)
    })
}

/// 对应上游 `getToken(mode, checkToken)`；错误以 HTTP 400 Answer 返回。
pub async fn get_token(mode: &str, check_token: &str) -> Result<String, Answer> {
    let mode = if mode.is_empty() { "none" } else { mode };
    match mode {
        "none" => Ok(String::new()),
        "fixed" => {
            if check_token.is_empty() {
                Err(Answer::new(
                    400,
                    json!({ "code": 400, "msg": "anticheat=fixed requires checkToken" }),
                    vec![],
                ))
            } else {
                Ok(check_token.to_string())
            }
        }
        "random" => Ok(random_placeholder().to_string()),
        "web" => {
            #[cfg(test)]
            {
                Ok(build_web_token("test-web-d"))
            }
            #[cfg(not(test))]
            {
                match get_web_d(false).await {
                    Ok(d) => Ok(build_web_token(&d)),
                    Err(e) => {
                        log::warn!("[anticheat] web token unavailable: {e}");
                        Ok(String::new())
                    }
                }
            }
        }
        "android" => {
            #[cfg(test)]
            {
                Ok(build_android_token(""))
            }
            #[cfg(not(test))]
            {
                let fail_mu = LAST_ANDROID_FAIL.get_or_init(|| Mutex::new(0));
                let last = *fail_mu.lock().unwrap_or_else(|e| e.into_inner());
                let now = now_ms() as u64;
                if now.saturating_sub(last) < ANDROID_MINT_RETRY_MS {
                    return Ok(build_android_token(""));
                }
                match get_android_dt(false).await {
                    Ok(dt) => Ok(build_android_token(&dt)),
                    Err(e) => {
                        *fail_mu.lock().unwrap_or_else(|e| e.into_inner()) = now;
                        log::warn!("[anticheat] android dt mint failed, falling back to offline token: {e}");
                        Ok(build_android_token(""))
                    }
                }
            }
        }
        other => Err(Answer::new(
            400,
            json!({ "code": 400, "msg": format!("unknown anticheat mode: {other}") }),
            vec![],
        )),
    }
}

#[cfg(test)]
mod token_vector_tests {
    use super::*;

    #[test]
    fn web_and_android_tokens_match_upstream_vectors() {
        let ts = 1_700_000_000_000u64;
        let uuid: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(
            build_web_token_with("ABC+/===", ts, &uuid),
            "9ca17ae2e6ffcda170e2e6eea2c149e9f1f3dec02af0feaec3b92a94aafad5f37aa1ee87a2b74b838f8fa6c44ba79fa392c23db39c9790ef5b829fee9e"
        );
        assert_eq!(
            build_android_token_with("DT+/===", ts, &uuid, true),
            "9ca17ae2e6fbcda170e2e6eea5d721ede3f3dea128e2beeedba139ad99a58db445baf0e5a6c44b939f8ba2c46f83b3bfa4b67b8887a18dd44a83fee4c3f72afafe00d9e43b8a9d8cabce52aceeaeb3d7448b868ca2c15bffe3ee9e"
        );
        assert_eq!(
            build_android_token_with("DT+/===", ts, &uuid, false),
            "9ca17ae2e6fbcda170e2e6eea5d721ede3f3dea128e2beeedba139ad99a58db445baf0e5a6c44b939f8ba2c46f83b3bfa4b67b8887a18dd44a83feb3"
        );
        assert_eq!(
            xor_decrypt(&build_web_token_with("ABC+/===", ts, &uuid)).unwrap(),
            r#"{"r":1,"d":"ABC+/===","b":"Pv64prc2IA4AAQAEAAeAmqC7qDYolQBA"}"#
        );
    }
}
