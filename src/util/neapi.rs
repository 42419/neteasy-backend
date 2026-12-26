//! 对应 NeteaseCloudMusicApi 的 `util/neapiConfig.js` 与 `util/neapiKey.js`：
//! 解码 `/register/neapikey` 下发的 ECFG（RSA + RC4 + zstd + 混淆 Lua 常量表）。
use base64::{engine::general_purpose::STANDARD, Engine};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use num_bigint::BigUint;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{Cursor, Read};

const CONFIG_PUBLIC_KEY_HEX: &str = "3048024100e4e79c1cb27a9fab7d2c740e99e923ec51c009169ec3a380c60404e01b060f0160cdc631d9fb7fe53b228a5ff11bee42b965d28c6c2036193f4ccdc7ed853d110203010001";
const CODE_XOR: [u32; 8] = [
    0x94b4f825, 0x977c6795, 0x327de32b, 0x16da5ba1, 0xcf55a2eb, 0x080bb445, 0x021af055, 0xfc56b8bd,
];
const STR_XOR: [u8; 16] = [
    0xae, 0xfd, 0xa2, 0xd1, 0x83, 0x2b, 0x51, 0x8a, 0x77, 0x41, 0xc3, 0x25, 0xfb, 0x26, 0x87, 0xf0,
];
const CHUNK_SIGNATURE: [u8; 4] = [0x7f, 0x45, 0x4c, 0x46];
const DIRECTION_ENCRYPT: i64 = 251;
const DIRECTION_DECRYPT: i64 = 503;
const KEY_LEN: usize = 32;

#[derive(Clone, Debug)]
pub struct NeapiKey {
    pub version: u16,
    pub key_blob: Vec<u8>,
    pub encrypt_key: Vec<u8>,
    pub decrypt_key: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct StoredNeapiKey {
    pub version: u16,
    #[serde(rename = "circleTime", skip_serializing_if = "Option::is_none")]
    pub circle_time: Option<serde_json::Value>,
    #[serde(rename = "fetchedAt")]
    pub fetched_at: u64,
    #[serde(rename = "keyBlob")]
    pub key_blob: String,
    #[serde(rename = "encryptKey")]
    pub encrypt_key: String,
    #[serde(rename = "decryptKey")]
    pub decrypt_key: String,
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
        nums.push(BigUint::from_bytes_be(&der[pos..pos + len]));
        pos += len;
    }
    Ok((nums[0].clone(), nums[1].clone()))
}

fn rsa_public_decrypt_pkcs1(der: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    let (n, e) = parse_der_ints(der)?;
    let k = (n.bits() as usize).div_ceil(8);
    if ciphertext.len() != k {
        return Err(format!("rsa ciphertext length {} != {k}", ciphertext.len()));
    }
    let c = BigUint::from_bytes_be(ciphertext);
    let m = c.modpow(&e, &n);
    let mb = m.to_bytes_be();
    let mut em = vec![0u8; k.saturating_sub(mb.len())];
    em.extend_from_slice(&mb);
    if em.len() != k || em.first() != Some(&0) || em.get(1) != Some(&1) {
        return Err("rsa pkcs1 padding error".into());
    }
    let sep = em
        .iter()
        .enumerate()
        .skip(2)
        .find(|(_, b)| **b == 0)
        .map(|(i, _)| i)
        .ok_or_else(|| "rsa pkcs1 separator missing".to_string())?;
    if sep < 10 {
        return Err("rsa pkcs1 padding too short".into());
    }
    Ok(em[sep + 1..].to_vec())
}

fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut s = [0u8; 256];
    for (i, slot) in s.iter_mut().enumerate() {
        *slot = i as u8;
    }
    let mut j = 0usize;
    for i in 0..256 {
        j = (j + s[i] as usize + key[i % key.len()] as usize) & 0xff;
        s.swap(i, j);
    }
    let mut out = vec![0u8; data.len()];
    let mut i = 0usize;
    j = 0usize;
    for (n, b) in data.iter().enumerate() {
        i = (i + 1) & 0xff;
        j = (j + s[i] as usize) & 0xff;
        s.swap(i, j);
        out[n] = b ^ s[(s[i] as usize + s[j] as usize) & 0xff];
    }
    out
}

fn zstd_decompress(input: &[u8]) -> Result<Vec<u8>, String> {
    fn try_decode(data: &[u8]) -> Result<Vec<u8>, String> {
        let mut dec = ruzstd::decoding::StreamingDecoder::new(Cursor::new(data))
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        dec.read_to_end(&mut out).map_err(|e| e.to_string())?;
        Ok(out)
    }
    match try_decode(input) {
        Ok(out) => Ok(out),
        Err(_) => {
            let mut patched = input.to_vec();
            patched.extend_from_slice(&[0x01, 0x00, 0x00]);
            try_decode(&patched)
        }
    }
}

fn unwrap_container(raw: &[u8]) -> Result<Vec<u8>, String> {
    if raw.len() < 68 {
        return Err("neapi config too short".into());
    }
    let der = hex::decode(CONFIG_PUBLIC_KEY_HEX).map_err(|e| e.to_string())?;
    let key = rsa_public_decrypt_pkcs1(&der, &raw[..64])?;
    let size = u32::from_le_bytes([raw[64], raw[65], raw[66], raw[67]]) as usize;
    if raw.len() < 68 + size {
        return Err("neapi config payload truncated".into());
    }
    let payload = rc4(&key, &raw[68..68 + size]);
    zstd_decompress(&payload)
}

#[derive(Clone, Debug)]
enum Const {
    Null,
    Int(i64),
    Str(String),
}

#[derive(Debug)]
struct Proto {
    code: Vec<u32>,
    consts: Vec<Const>,
    upvals: Vec<(u8, u8)>,
    protos: Vec<Proto>,
}

struct ChunkReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ChunkReader<'a> {
    fn new(buf: &'a [u8], pos: usize) -> Self {
        Self { buf, pos }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.buf.len() {
            return Err("neapi chunk truncated".into());
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn i64(&mut self) -> Result<i64, String> {
        let b = self.take(8)?;
        Ok(i64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }
    fn skip(&mut self, n: usize) -> Result<(), String> {
        self.take(n).map(|_| ())
    }
    fn string(&mut self) -> Result<Option<String>, String> {
        let mut size = self.u8()? as usize;
        if size == 0 {
            return Ok(None);
        }
        if size == 0xff {
            size = self.u32()? as usize;
        }
        if size == 0 {
            return Ok(None);
        }
        let body = self.take(size - 1)?;
        let out: Vec<u8> = body
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ STR_XOR[i & 0x0f])
            .collect();
        Ok(Some(String::from_utf8_lossy(&out).into_owned()))
    }
}

fn load_proto(r: &mut ChunkReader) -> Result<Proto, String> {
    let _source = r.string()?;
    let _linedefined = r.u32()?;
    let _lastlinedefined = r.u32()?;
    let _numparams = r.u8()?;
    let _isvararg = r.u8()?;
    let _maxstack = r.u8()?;

    let count = r.u32()? as usize;
    let mut code = Vec::with_capacity(count);
    for i in 0..count {
        code.push(r.u32()? ^ CODE_XOR[i & 7]);
    }

    let count = r.u32()? as usize;
    let mut consts = Vec::with_capacity(count);
    for _ in 0..count {
        let tag = r.u8()?;
        let c = match tag {
            0 => Const::Null,
            1 => {
                let _ = r.u8()?;
                Const::Null
            }
            3 => {
                r.skip(8)?;
                Const::Null
            }
            19 => Const::Int(r.i64()?),
            _ => match r.string()? {
                Some(s) => Const::Str(s),
                None => Const::Null,
            },
        };
        consts.push(c);
    }

    let count = r.u32()? as usize;
    let mut upvals = Vec::with_capacity(count);
    for _ in 0..count {
        upvals.push((r.u8()?, r.u8()?));
    }

    let count = r.u32()? as usize;
    let mut protos = Vec::with_capacity(count);
    for _ in 0..count {
        protos.push(load_proto(r)?);
    }

    let count = r.u32()? as usize;
    r.skip(4 * count)?;
    let count = r.u32()? as usize;
    for _ in 0..count {
        let _ = r.string()?;
        let _ = r.u32()?;
        let _ = r.u32()?;
    }
    let count = r.u32()? as usize;
    for _ in 0..count {
        let _ = r.string()?;
    }
    Ok(Proto {
        code,
        consts,
        upvals,
        protos,
    })
}

fn load_chunk(buf: &[u8]) -> Result<Proto, String> {
    if buf.len() < 4 || buf[..4] != CHUNK_SIGNATURE {
        return Err("neapi config is not a chunk".into());
    }
    let mut r = ChunkReader::new(buf, 33);
    let _ = r.u8()?;
    load_proto(&mut r)
}

fn op(ins: u32) -> u32 {
    ins & 0x3f
}
fn arg_a(ins: u32) -> u8 {
    ((ins >> 6) & 0xff) as u8
}
fn arg_b(ins: u32) -> u32 {
    (ins >> 23) & 0x1ff
}
fn arg_c(ins: u32) -> u32 {
    (ins >> 14) & 0x1ff
}
fn arg_bx(ins: u32) -> usize {
    ((ins >> 14) & 0x3ffff) as usize
}

fn main_registers(main: &Proto) -> std::collections::HashMap<u8, Const> {
    let mut regs = std::collections::HashMap::new();
    for ins in &main.code {
        if op(*ins) == 1 {
            let val = main
                .consts
                .get(arg_bx(*ins))
                .cloned()
                .unwrap_or(Const::Null);
            regs.insert(arg_a(*ins), val);
        }
    }
    regs
}

fn extract_key_offsets(script: &Proto) -> Result<std::collections::HashMap<i64, i64>, String> {
    let create_ctx = script
        .protos
        .first()
        .ok_or_else(|| "neapi config has no create_ctx".to_string())?;
    let regs = main_registers(script);
    let mut offsets: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
    let mut pending: Option<i64> = None;
    for ins in &create_ctx.code {
        let code = op(*ins);
        if code == 31 {
            let c = arg_c(*ins);
            if c & 0x100 != 0 {
                if let Some(Const::Int(v)) = create_ctx.consts.get((c & 0xff) as usize) {
                    pending = Some(*v);
                }
            }
        } else if code == 5 {
            if let Some(dir) = pending {
                let arg_b = arg_b(*ins) as usize;
                if let Some(up) = create_ctx.upvals.get(arg_b) {
                    if up.0 == 1 {
                        if let Some(Const::Int(v)) = regs.get(&up.1) {
                            offsets.insert(dir, *v);
                            pending = None;
                        }
                    }
                }
            }
        }
    }
    if !offsets.contains_key(&DIRECTION_ENCRYPT) || !offsets.contains_key(&DIRECTION_DECRYPT) {
        return Err("neapi config script has an unexpected direction table".into());
    }
    Ok(offsets)
}

fn valid_base64_blob(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut eq = 0usize;
    while eq < 2 && eq < bytes.len() && bytes[bytes.len() - 1 - eq] == b'=' {
        eq += 1;
    }
    let core_len = bytes.len() - eq;
    if core_len < 64 {
        return false;
    }
    bytes[..core_len]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'+' || *b == b'/')
}

fn extract_key_blob(script: &Proto) -> Result<Vec<u8>, String> {
    let mut blob: Option<&str> = None;
    for c in &script.consts {
        if let Const::Str(s) = c {
            if valid_base64_blob(s) && blob.map(|b| s.len() > b.len()).unwrap_or(true) {
                blob = Some(s);
            }
        }
    }
    let blob = blob.ok_or_else(|| "neapi config has no key blob".to_string())?;
    STANDARD.decode(blob).map_err(|e| e.to_string())
}

pub fn decode_config(raw: &[u8]) -> Result<NeapiKey, String> {
    let ecfg = unwrap_container(raw)?;
    if ecfg.len() < 6 {
        return Err("neapi ecfg too short".into());
    }
    let version = u16::from_be_bytes([ecfg[4], ecfg[5]]);
    let script = load_chunk(&ecfg[6..])?;
    let offsets = extract_key_offsets(&script)?;
    let key_blob = extract_key_blob(&script)?;
    let slice = |direction: i64| {
        let start = (offsets[&direction].max(0) as usize).min(key_blob.len());
        let end = (start + KEY_LEN).min(key_blob.len());
        key_blob[start..end].to_vec()
    };
    let encrypt_key = slice(DIRECTION_ENCRYPT);
    let decrypt_key = slice(DIRECTION_DECRYPT);
    Ok(NeapiKey {
        version,
        key_blob,
        encrypt_key,
        decrypt_key,
    })
}

pub fn key_offsets_blob_index(blob: &[u8], key: &[u8]) -> i64 {
    if key.is_empty() || key.len() > blob.len() {
        return -1;
    }
    blob.windows(key.len())
        .position(|w| w == key)
        .map(|p| p as i64)
        .unwrap_or(-1)
}

pub fn load_neapi_key_from(path: &std::path::Path) -> Option<StoredNeapiKey> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_neapi_key_to(
    path: &std::path::Path,
    config: &NeapiKey,
    circle_time: Option<serde_json::Value>,
) -> StoredNeapiKey {
    let stored = StoredNeapiKey {
        version: config.version,
        circle_time,
        fetched_at: crate::util::index::now_ms() as u64,
        key_blob: STANDARD.encode(&config.key_blob),
        encrypt_key: STANDARD.encode(&config.encrypt_key),
        decrypt_key: STANDARD.encode(&config.decrypt_key),
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(&stored) {
        let _ = std::fs::write(path, text);
    }
    stored
}

pub fn decode_b64_tolerant(s: &str) -> Result<Vec<u8>, String> {
    let t: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    STANDARD
        .decode(&t)
        .or_else(|_| {
            base64::engine::general_purpose::STANDARD_NO_PAD.decode(t.trim_end_matches('='))
        })
        .map_err(|e| e.to_string())
}

const NEAPI_MAGIC: &[u8; 4] = b"CSJM";

fn parse_neapi_body(text: &str) -> Result<Value, String> {
    match serde_json::from_str::<Value>(text) {
        Ok(v) => Ok(v),
        Err(err) => {
            if let Some(boundary) = text.find("}{") {
                serde_json::from_str::<Value>(&text[..boundary + 1]).map_err(|_| err.to_string())
            } else {
                Err(err.to_string())
            }
        }
    }
}

/// 按上游 `encrypt.neapi` 的固定 nonce/ad 版本（供测试使用）。
pub fn encrypt_neapi_with(
    data: &str,
    key: &NeapiKey,
    nonce: &[u8; 12],
    ad: &[u8; 16],
) -> Result<String, String> {
    if key.encrypt_key.len() != 32 {
        return Err("invalid neapi encryptKey length".into());
    }
    let cipher = ChaCha20Poly1305::new_from_slice(&key.encrypt_key).map_err(|e| e.to_string())?;
    let mut compressed = Vec::new();
    ruzstd::encoding::compress(
        data.as_bytes(),
        &mut compressed,
        ruzstd::encoding::CompressionLevel::Fastest,
    );
    let sealed = cipher
        .encrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: &compressed,
                aad: ad,
            },
        )
        .map_err(|e| e.to_string())?;
    let mut header = Vec::with_capacity(8 + 12 + 1 + 16 + 4);
    header.extend_from_slice(NEAPI_MAGIC);
    header.push((key.version >> 8) as u8);
    header.push((key.version & 0xff) as u8);
    header.extend_from_slice(&(nonce.len() as u16).to_le_bytes());
    header.extend_from_slice(nonce);
    header.push(ad.len() as u8);
    header.extend_from_slice(ad);
    header.extend_from_slice(&(sealed.len() as u32).to_le_bytes());
    header.extend_from_slice(&sealed);
    Ok(STANDARD.encode(header))
}

/// 对应上游 `encrypt.neapi`：zstd 压缩 + ChaCha20-Poly1305，外层是 CSJM 容器再 base64。
pub fn encrypt_neapi(data: &str, key: &NeapiKey) -> Result<String, String> {
    use rand::RngCore;
    let mut nonce = [0u8; 12];
    let mut ad = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut nonce);
    rand::thread_rng().fill_bytes(&mut ad);
    encrypt_neapi_with(data, key, &nonce, &ad)
}

/// 对应上游 `encrypt.neapiResDecrypt`。
pub fn decrypt_neapi(body: &str, key: &NeapiKey) -> Result<Value, String> {
    if key.decrypt_key.len() != 32 {
        return Err("invalid neapi decryptKey length".into());
    }
    let raw = decode_b64_tolerant(body.trim())?;
    if raw.len() < 8 {
        return Err("neapi response too short".into());
    }
    let nonce_len = u16::from_le_bytes([raw[6], raw[7]]) as usize;
    if raw.len() < 9 + nonce_len {
        return Err("neapi response truncated".into());
    }
    let nonce = &raw[8..8 + nonce_len];
    let ad_len = raw[8 + nonce_len] as usize;
    let ad_start = 9 + nonce_len;
    if raw.len() < ad_start + ad_len + 4 {
        return Err("neapi response truncated".into());
    }
    let ad = &raw[ad_start..ad_start + ad_len];
    let offset = ad_start + ad_len;
    let sealed_len = u32::from_le_bytes(
        raw[offset..offset + 4]
            .try_into()
            .map_err(|_| "neapi length".to_string())?,
    ) as usize;
    let sealed_start = offset + 4;
    if raw.len() < sealed_start + sealed_len || sealed_len < 16 {
        return Err("neapi response truncated".into());
    }
    let sealed = &raw[sealed_start..sealed_start + sealed_len];
    let cipher = ChaCha20Poly1305::new_from_slice(&key.decrypt_key).map_err(|e| e.to_string())?;
    let compressed = cipher
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: sealed,
                aad: ad,
            },
        )
        .map_err(|e| e.to_string())?;
    let plain = zstd_decompress(&compressed)?;
    let text = String::from_utf8(plain).map_err(|e| e.to_string())?;
    parse_neapi_body(&text)
}

/// 把持久化配置还原成加解密用的 `NeapiKey`。
pub fn stored_to_key(stored: &StoredNeapiKey) -> Result<NeapiKey, String> {
    Ok(NeapiKey {
        version: stored.version,
        key_blob: decode_b64_tolerant(&stored.key_blob)?,
        encrypt_key: decode_b64_tolerant(&stored.encrypt_key)?,
        decrypt_key: decode_b64_tolerant(&stored.decrypt_key)?,
    })
}

#[cfg(test)]
mod neapi_crypto_tests {
    use super::*;

    #[test]
    fn decrypts_node_generated_container() {
        let key = NeapiKey {
            version: 256,
            key_blob: vec![],
            encrypt_key: vec![],
            decrypt_key: (1u8..=32).collect(),
        };
        let body = "Q1NKTQEADAAAAQIDBAUGBwgJCgsQMjM0NTY3ODk6Ozw9Pj9AQUkAAADIHpol0JOVV97OcbQ2OzJZQkTdOAGCOmoj8QpvzWL/vAUGv5/UOPk8C7Ss2b9JwnJQcx2BmL28RaUbXIm0PB6lCvRqxWjm31N7";
        let v = decrypt_neapi(body, &key).unwrap();
        assert_eq!(v["code"], 200);
        assert_eq!(v["nested"]["a"], "中文");
        assert_eq!(v["nested"]["b"], serde_json::json!([1, 2, 3]));
    }

    #[test]
    fn encrypt_container_roundtrips_and_matches_header_format() {
        let key = NeapiKey {
            version: 0x0102,
            key_blob: vec![],
            encrypt_key: (1u8..=32).collect(),
            decrypt_key: (1u8..=32).collect(),
        };
        let nonce = [7u8; 12];
        let ad = [9u8; 16];
        let b64 = encrypt_neapi_with(r#"{"code":200,"text":"你好"}"#, &key, &nonce, &ad).unwrap();
        let raw = STANDARD.decode(&b64).unwrap();
        assert_eq!(&raw[0..4], b"CSJM");
        assert_eq!(&raw[4..6], &[1, 2]);
        assert_eq!(u16::from_le_bytes([raw[6], raw[7]]), 12);
        assert_eq!(&raw[8..20], &nonce);
        assert_eq!(raw[20], 16);
        assert_eq!(&raw[21..37], &ad);
        let v = decrypt_neapi(&b64, &key).unwrap();
        assert_eq!(v["code"], 200);
        assert_eq!(v["text"], "你好");
    }

    #[test]
    fn decrypt_handles_back_to_back_json_documents() {
        let key = NeapiKey {
            version: 1,
            key_blob: vec![],
            encrypt_key: (1u8..=32).collect(),
            decrypt_key: (1u8..=32).collect(),
        };
        let nonce = [1u8; 12];
        let ad = [2u8; 16];
        let b64 = encrypt_neapi_with(r#"{"code":200}{"code":200}"#, &key, &nonce, &ad).unwrap();
        let v = decrypt_neapi(&b64, &key).unwrap();
        assert_eq!(v["code"], 200);
    }
}
