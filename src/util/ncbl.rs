//! NCBL 加密与 PLV/PLD 上报工具（对应 `util/ncbl.js`）。
use crate::util::config::CL_DOMAIN3;
use crate::util::index::now_ms;
use num_bigint::BigUint;
use rand::{Rng, RngCore};
use serde_json::{json, Map, Value};

const SIGMA: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];
const RSA_N_HEX: &str = "fd90bd466ff9bc8a3fec2fbcf263b90d5c564879fa5d7aab89b31c1d5cb4139d";
const RSA_E: u64 = 65537;
const HEADER_FIXED_LEN: usize = 70;
const META_BLOCK_TYPE: u16 = 0x4343;
const DEFAULT_MAX_FRAME: usize = 0x8000;
const FIELD_SEP: char = '\x01';

fn rotl(x: u32, n: u32) -> u32 {
    x.rotate_left(n)
}

fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = rotl(s[d], 16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = rotl(s[b], 12);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = rotl(s[d], 8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = rotl(s[b], 7);
}

fn chacha_block(key: &[u8], counter: u32, nonce: &[u8]) -> [u8; 64] {
    let mut state = [0u32; 16];
    state[..4].copy_from_slice(&SIGMA);
    for i in 0..8 {
        let p = i * 4;
        state[4 + i] = u32::from_le_bytes([key[p], key[p + 1], key[p + 2], key[p + 3]]);
    }
    state[12] = counter;
    for i in 0..3 {
        let p = i * 4;
        state[13 + i] = u32::from_le_bytes([nonce[p], nonce[p + 1], nonce[p + 2], nonce[p + 3]]);
    }
    let mut work = state;
    for _ in 0..10 {
        quarter_round(&mut work, 0, 4, 8, 12);
        quarter_round(&mut work, 1, 5, 9, 13);
        quarter_round(&mut work, 2, 6, 10, 14);
        quarter_round(&mut work, 3, 7, 11, 15);
        quarter_round(&mut work, 0, 5, 10, 15);
        quarter_round(&mut work, 1, 6, 11, 12);
        quarter_round(&mut work, 2, 7, 8, 13);
        quarter_round(&mut work, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        let w = work[i].wrapping_add(state[i]);
        out[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
    }
    out
}

pub fn chacha20(key: &[u8], counter: u32, nonce: &[u8], data: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    let mut off = 0usize;
    while off < data.len() {
        let ks = chacha_block(key, counter.wrapping_add((off >> 6) as u32), nonce);
        let end = (off + 64).min(data.len());
        for i in off..end {
            out[i] = data[i] ^ ks[i - off];
        }
        off += 64;
    }
    out
}

pub fn rsa_wrap(key_a: &[u8]) -> Vec<u8> {
    let n = BigUint::from_bytes_be(&hex::decode(RSA_N_HEX).unwrap_or_default());
    let e = BigUint::from(RSA_E);
    let m = BigUint::from_bytes_be(key_a);
    let c = m.modpow(&e, &n);
    let bytes = c.to_bytes_be();
    let mut out = vec![0u8; 32usize.saturating_sub(bytes.len())];
    out.extend_from_slice(&bytes);
    if out.len() > 32 {
        out = out[out.len() - 32..].to_vec();
    }
    out
}

fn zstd_compress(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    ruzstd::encoding::compress(input, &mut out, ruzstd::encoding::CompressionLevel::Fastest);
    out
}

fn write_u16_le(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn write_u32_le(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

pub struct EncryptedNcbl {
    pub payload: Vec<u8>,
}

pub fn encrypt_ncbl(meta: &str, body: &str) -> Result<EncryptedNcbl, String> {
    let meta_buf = meta.as_bytes();
    let body_buf = body.as_bytes();
    let mut key_a = vec![0u8; 32];
    rand::thread_rng().fill_bytes(&mut key_a);
    if key_a[0] >= 0xa3 {
        key_a[0] = 0xa2;
    }
    let key_b = rsa_wrap(&key_a);

    let mut uuid = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut uuid);
    uuid[6] = (uuid[6] & 0x0f) | 0x40;
    uuid[8] = (uuid[8] & 0x3f) | 0x80;
    let nonce = &uuid[..12];
    let counter = u32::from_le_bytes([uuid[12], uuid[13], uuid[14], uuid[15]]) >> 2;
    let base_seq = rand::thread_rng().gen::<u16>() as u32;

    let meta_cipher = chacha20(&key_b, counter, nonce, meta_buf);
    let mut meta_block = Vec::new();
    write_u16_le(&mut meta_block, META_BLOCK_TYPE);
    write_u16_le(&mut meta_block, meta_cipher.len() as u16);
    meta_block.extend_from_slice(&meta_cipher);
    let header_len = HEADER_FIXED_LEN + meta_block.len();

    let compressed = zstd_compress(body_buf);
    let mut trailing = Vec::new();
    let mut seq = base_seq;
    let mut off = 0usize;
    loop {
        let end = (off + DEFAULT_MAX_FRAME).min(compressed.len());
        let slice = if off <= compressed.len() {
            &compressed[off.min(compressed.len())..end]
        } else {
            &[][..]
        };
        let cipher = chacha20(&key_a, counter, nonce, slice);
        write_u16_le(&mut trailing, cipher.len() as u16);
        write_u32_le(&mut trailing, seq);
        trailing.extend_from_slice(&cipher);
        seq += 1;
        if compressed.is_empty() {
            break;
        }
        off += DEFAULT_MAX_FRAME;
        if off >= compressed.len() {
            break;
        }
    }
    let frame_count = seq - base_seq;

    let mut header = vec![0u8; HEADER_FIXED_LEN];
    header[0..4].copy_from_slice(b"NCBL");
    header[4..8].copy_from_slice(&3u32.to_le_bytes());
    header[8..10].copy_from_slice(&(header_len as u16).to_le_bytes());
    header[10..26].copy_from_slice(&uuid);
    header[26..58].copy_from_slice(&key_b[..32]);
    header[58..62].copy_from_slice(&base_seq.to_le_bytes());
    header[62..66].copy_from_slice(&(base_seq + frame_count - 1).to_le_bytes());
    header[66..70].copy_from_slice(&(trailing.len() as u32).to_le_bytes());

    let mut payload = Vec::with_capacity(header.len() + meta_block.len() + trailing.len());
    payload.extend_from_slice(&header);
    payload.extend_from_slice(&meta_block);
    payload.extend_from_slice(&trailing);
    Ok(EncryptedNcbl { payload })
}

pub struct Context {
    pub app_id: String,
    pub app_nsm: String,
    pub app_cid: String,
    pub app_channel: String,
    pub app_version: String,
    pub app_version_code: String,
    pub app_build_code: String,
    pub device_id: String,
    pub device_ti: String,
    pub device_sign: String,
    pub device_model: String,
    pub device_nnid: String,
    pub device_nuid: String,
    pub device_csrf: String,
    pub device_system_type: String,
    pub device_system_version: String,
    pub auth_id: String,
    pub auth_token: String,
    pub auth_session_id: String,
    pub auth_vip_type: String,
    pub start_time: u128,
    pub process_id: u32,
}

fn pick(cookie: &crate::util::index::Cookie, key: &str, default: &str) -> String {
    cookie
        .get(key)
        .filter(|v| !v.is_empty())
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

pub fn extract_context(cookie: &crate::util::index::Cookie) -> Context {
    let mut rng = rand::thread_rng();
    let cid = pick(cookie, "WNMCID", "");
    let cid = if cid.is_empty() {
        let mut r = [0u8; 3];
        rng.fill_bytes(&mut r);
        format!("{}.{}.01.0", hex::encode(r), now_ms())
    } else {
        cid
    };
    Context {
        app_id: pick(cookie, "appid", ""),
        app_nsm: pick(cookie, "WEVNSM", "1.0.0"),
        app_cid: cid,
        app_channel: pick(cookie, "channel", "netease"),
        app_version: pick(cookie, "appver", "3.1.35"),
        app_version_code: pick(cookie, "versioncode", "205293"),
        app_build_code: pick(cookie, "buildver", ""),
        device_id: cookie
            .get("deviceId")
            .filter(|v| !v.is_empty())
            .or_else(|| cookie.get("sDeviceId").filter(|v| !v.is_empty()))
            .cloned()
            .unwrap_or_default(),
        device_ti: pick(cookie, "NMTID", ""),
        device_sign: pick(cookie, "clientSign", ""),
        device_model: cookie
            .get("mode")
            .filter(|v| !v.is_empty())
            .or_else(|| cookie.get("mobilename").filter(|v| !v.is_empty()))
            .cloned()
            .unwrap_or_default(),
        device_nnid: pick(cookie, "_ntes_nnid", ","),
        device_nuid: pick(cookie, "_ntes_nuid", ""),
        device_csrf: pick(cookie, "__csrf", ""),
        device_system_type: pick(cookie, "os", "pc"),
        device_system_version: pick(
            cookie,
            "osver",
            "Microsoft-Windows-10-Professional-build-19045-64bit",
        ),
        auth_id: pick(cookie, "uid", ""),
        auth_token: pick(cookie, "MUSIC_U", ""),
        auth_session_id: pick(cookie, "JSESSIONID-WYYY", ""),
        auth_vip_type: pick(cookie, "vipType", ""),
        start_time: now_ms(),
        process_id: rng.gen_range(0..90000u32) + 10000,
    }
}

pub struct SongInfo {
    pub id: f64,
    pub name: String,
    pub artist: String,
    pub bitrate: f64,
    pub level: Value,
    pub vip: bool,
    pub time: f64,
}

pub struct SourceInfo {
    pub id: String,
    pub name: Value,
}

fn num_value(v: f64) -> Value {
    if !v.is_finite() {
        return Value::Null;
    }
    if v.fract() == 0.0 && v.abs() < 9e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}

pub fn format_js_number(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else if v.is_infinite() {
        if v.is_sign_negative() {
            "-Infinity".into()
        } else {
            "Infinity".into()
        }
    } else if v == 0.0 {
        "0".into()
    } else if v.fract() == 0.0 && v.abs() < 1e21 {
        if v.abs() < 9e15 {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    } else {
        format!("{v}")
    }
}

pub fn build_plv(ctx: &Context, song: &SongInfo, source: &SourceInfo) -> Value {
    let now = now_ms();
    let song_id = format_js_number(song.id);
    let add_refer = format!(
        "[F:63][{now}#933#{}#{}#c9156c3][e][2][23][cell_pc_songlist_song:2|page_pc_songlist_songflow|page_mine_like_music][{song_id}:song:x:x|:::|{}:list::]",
        ctx.app_version, ctx.app_version_code, source.id
    );
    let multi_refers = vec![
        "[F:26][s][18][_ai]".to_string(),
        "[F:26][s][12][_ai]".to_string(),
        format!(
            "[F:63][{now}#933#{}#{}#c9156c3][e][2][8][cell_pc_main_tab_entrance:6|page_pc_main_tab][我喜欢的音乐:spm::|:::]",
            ctx.app_version, ctx.app_version_code
        ),
        "[F:26][s][5][_ai]".to_string(),
        "[F:26][s][0][_ai]".to_string(),
    ];
    let mut m = Map::new();
    m.insert("mode".into(), json!("circulation"));
    m.insert("download".into(), json!(0));
    m.insert("alg".into(), json!(""));
    m.insert("status".into(), json!("front"));
    m.insert("id".into(), json!(song_id));
    m.insert("bitrate".into(), num_value(song.bitrate));
    m.insert("type".into(), json!("song"));
    m.insert("is_listentogether".into(), json!(0));
    m.insert("source".into(), source.name.clone());
    m.insert("is_heart".into(), json!(0));
    m.insert("resource_ratio".into(), json!(""));
    m.insert("resource_time".into(), num_value(song.time));
    m.insert("musiceffect_id".into(), json!(""));
    m.insert("app_mode".into(), json!(2));
    m.insert("bitrate_level".into(), song.level.clone());
    m.insert("_addrefer".into(), json!(add_refer));
    m.insert("_multirefers".into(), json!(multi_refers));
    m.insert("vipType".into(), json!(ctx.auth_vip_type));
    m.insert("fee".into(), json!(1));
    m.insert("file".into(), json!(4));
    m.insert("rightSource".into(), json!(0));
    m.insert("sourceId".into(), json!(source.id));
    m.insert("sourcetype".into(), json!("track"));
    m.insert("libra_abt".into(), json!(""));
    m.insert("channel".into(), json!(ctx.app_channel));
    m.insert("curStartChannel".into(), json!(""));
    Value::Object(m)
}

pub fn build_pld(ctx: &Context, song: &SongInfo, source: &SourceInfo, played: f64) -> Value {
    let now = now_ms();
    let song_id = format_js_number(song.id);
    let add_refer = format!(
        "[F:63][{now}#616#{}#{}#c9156c3][e][2][92][btn_pc_cover_play|cell_pc_songlist_song:6|page_pc_songlist_songflow|page_mine_like_music][:::|{song_id}:song:x:x|:::|{}:list::]",
        ctx.app_version, ctx.app_version_code, source.id
    );
    let multi_refers = vec![
        "[F:26][s][87][_ai]".to_string(),
        "[F:26][s][81][_ai]".to_string(),
        "[F:26][s][75][_ai]".to_string(),
        "[F:26][s][69][_ai]".to_string(),
        "[F:26][s][63][_ai]".to_string(),
    ];
    let mut m = Map::new();
    m.insert("mode".into(), json!("circulation"));
    m.insert("download".into(), json!(0));
    m.insert("alg".into(), json!(""));
    m.insert("status".into(), json!("front"));
    m.insert("id".into(), json!(song_id));
    m.insert("time".into(), num_value(played));
    m.insert("type".into(), json!("song"));
    m.insert("is_listentogether".into(), json!(0));
    m.insert("source".into(), source.name.clone());
    m.insert("is_heart".into(), json!(0));
    m.insert("realtime".into(), num_value(played));
    m.insert("resource_ratio".into(), json!(""));
    m.insert("resource_time".into(), num_value(song.time));
    m.insert("musiceffect_id".into(), json!("1001"));
    m.insert("app_mode".into(), json!(1));
    m.insert("lyriceffect".into(), json!("default"));
    m.insert("displayMode".into(), json!("classic"));
    m.insert("bitrate".into(), num_value(song.bitrate));
    m.insert("bitrate_level".into(), song.level.clone());
    m.insert("_addrefer".into(), json!(add_refer));
    m.insert("_multirefers".into(), json!(multi_refers));
    m.insert("vipType".into(), json!(ctx.auth_vip_type));
    m.insert("fee".into(), json!(8));
    m.insert("file".into(), json!(4));
    m.insert("rightSource".into(), json!(0));
    m.insert("sourceId".into(), json!(source.id));
    m.insert("sourcetype".into(), json!("track"));
    m.insert("end".into(), json!("interrupt"));
    m.insert("libra_abt".into(), json!(""));
    m.insert("channel".into(), json!(ctx.app_channel));
    m.insert("curStartChannel".into(), json!(""));
    Value::Object(m)
}

pub fn build_record(ts: i64, action: &str, data: &Value) -> String {
    let json = match data {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    format!("{ts}{FIELD_SEP}{action}{FIELD_SEP}{json}")
}

pub fn build_meta_json(ctx: &Context) -> String {
    let mut m = Map::new();
    m.insert("JSESSIONID-WYYY".into(), json!(ctx.auth_session_id));
    m.insert("MUSIC_U".into(), json!(ctx.auth_token));
    m.insert("NMTID".into(), json!(ctx.device_ti));
    m.insert("WEVNSM".into(), json!(ctx.app_nsm));
    m.insert("WNMCID".into(), json!(ctx.app_cid));
    m.insert("__csrf".into(), json!(ctx.device_csrf));
    m.insert("_iuqxldmzr_".into(), json!("33"));
    m.insert("_ntes_nnid".into(), json!(ctx.device_nnid));
    m.insert("_ntes_nuid".into(), json!(ctx.device_nuid));
    m.insert(
        "appver".into(),
        json!(format!("{}.{}", ctx.app_version, ctx.app_version_code)),
    );
    m.insert("channel".into(), json!(ctx.app_channel));
    m.insert("clientSign".into(), json!(ctx.device_sign));
    m.insert("deviceId".into(), json!(ctx.device_id));
    m.insert("mode".into(), json!(ctx.device_model));
    m.insert("ntes_kaola_ad".into(), json!("1"));
    m.insert("os".into(), json!(ctx.device_system_type));
    m.insert("osver".into(), json!(ctx.device_system_version));
    Value::Object(m).to_string()
}

pub fn build_cookie_str(ctx: &Context) -> String {
    [
        format!("JSESSIONID-WYYY={}", ctx.auth_session_id),
        format!("MUSIC_U={}", ctx.auth_token),
        format!("NMTID={}", ctx.device_ti),
        format!("WEVNSM={}", ctx.app_nsm),
        format!("WNMCID={}", ctx.app_cid),
        format!("__csrf={}", ctx.device_csrf),
        "__remember_me=true".to_string(),
        "_iuqxldmzr_=33".to_string(),
        format!("_ntes_nnid={}", ctx.device_nnid),
        format!("_ntes_nuid={}", ctx.device_nuid),
        format!("appver={}.{}", ctx.app_version, ctx.app_version_code),
        format!("channel={}", ctx.app_channel),
        format!("clientSign={}", ctx.device_sign),
        format!("deviceId={}", ctx.device_id),
        format!("mode={}", ctx.device_model),
        "ntes_kaola_ad=1".to_string(),
        format!("os={}", ctx.device_system_type),
        format!("osver={}", ctx.device_system_version),
    ]
    .join("; ")
}

pub struct UploadResult {
    pub success: bool,
    pub file_name: String,
    pub payload_len: usize,
    pub resp_body: Value,
}

pub async fn do_upload(
    client: &reqwest::Client,
    ctx: &Context,
    meta_json: &str,
    body: &str,
    cookie_str: &str,
) -> Result<UploadResult, String> {
    let upload_url = format!("{CL_DOMAIN3}/api/clientlog/encrypt/upload?multiupload=true");
    let encrypted = encrypt_ncbl(meta_json, body)?;
    let payload = encrypted.payload;
    let (boundary, file_name) = {
        let mut rng = rand::thread_rng();
        let boundary: String = (0..32)
            .map(|_| format!("{:x}", rng.gen_range(0..16u8)))
            .collect();
        let file_name = format!(
            "op_{}_0_{}",
            rng.gen_range(0..90000u32) + 10000,
            rng.gen_range(1..=4294967295u64)
        );
        (boundary, file_name)
    };
    let header = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\nContent-Type: multipart/form-data\r\n\r\n"
    );
    let footer = format!("\r\n--{boundary}--\r\n");
    let mut multipart = Vec::with_capacity(header.len() + payload.len() + footer.len());
    multipart.extend_from_slice(header.as_bytes());
    multipart.extend_from_slice(&payload);
    multipart.extend_from_slice(footer.as_bytes());

    let ua = format!(
        "Mozilla/5.0 (Windows NT 10.0; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Safari/537.36 Chrome/91.0.4472.164 NeteaseMusicDesktop/{}",
        ctx.app_version
    );
    let resp = client
        .post(&upload_url)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .header("Referer", "https://music.163.com/di")
        .header("User-Agent", ua)
        .header("Accept-Encoding", "gzip,deflate")
        .header("Accept-Language", "zh-CN,zh;q=0.8")
        .header("Cookie", cookie_str)
        .body(multipart)
        .timeout(std::time::Duration::from_millis(15000))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let text = resp.text().await.map_err(|e| e.to_string())?;
    let resp_body: Value = serde_json::from_str(&text).unwrap_or_else(|_| Value::String(text));
    let code_ok = resp_body.get("code").and_then(Value::as_i64) == Some(200);
    let successfiles = resp_body.pointer("/data/successfiles");
    let contains_file = match successfiles {
        Some(Value::Array(arr)) => arr
            .iter()
            .any(|v| v.as_str().map(|s| s == file_name).unwrap_or(false)),
        Some(Value::String(s)) => s.contains(&file_name),
        _ => false,
    };
    Ok(UploadResult {
        success: code_ok && contains_file,
        file_name,
        payload_len: payload.len(),
        resp_body,
    })
}

/// 将任意 JSON 值按 JS 真值判断；用于 scrobble_v1 的 `code || -1`。
pub fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chacha20_and_rsa_wrap_match_upstream_vectors() {
        let key: Vec<u8> = (0..32u8).collect();
        let nonce: Vec<u8> = (10..22u8).collect();
        let data = b"hello chacha20 world, hello chacha20 world, hello chacha20 world!";
        assert_eq!(
            hex::encode(chacha20(&key, 7, &nonce, data)),
            "0f5f03a1c58e4927d67542386a1c808367c94f30460025c64abd6151f673b3b5c7835ed17704d2a32382ece648a40a05a4e752fff5a6bf6f0cd54a66a911238394"
        );
        let mut ka = [0x42u8; 32];
        ka[0] = 0xa3;
        assert_eq!(
            hex::encode(rsa_wrap(&ka)),
            "bc61afa2716cb416654c66143e349f22248ecf551e0c8e1ee70ac20673a8a052"
        );
    }

    #[test]
    fn ncbl_payload_metadata_decrypts_and_frames_are_consistent() {
        let meta = r#"{"MUSIC_U":"token","deviceId":"abc"}"#;
        let body = "1700000000\x01_plv\x01{\"id\":\"1\"}";
        let enc = encrypt_ncbl(meta, body).unwrap();
        let p = &enc.payload;
        assert_eq!(&p[0..4], b"NCBL");
        assert_eq!(u32::from_le_bytes(p[4..8].try_into().unwrap()), 3);
        let header_len = u16::from_le_bytes(p[8..10].try_into().unwrap()) as usize;
        let uuid = &p[10..26];
        assert_eq!(uuid[6] & 0xf0, 0x40);
        assert_eq!(uuid[8] & 0xc0, 0x80);
        let key_b = &p[26..58];
        let nonce = &uuid[..12];
        let counter = u32::from_le_bytes(uuid[12..16].try_into().unwrap()) >> 2;
        assert_eq!(u16::from_le_bytes(p[70..72].try_into().unwrap()), 0x4343);
        let meta_len = u16::from_le_bytes(p[72..74].try_into().unwrap()) as usize;
        let meta_plain = chacha20(key_b, counter, nonce, &p[74..74 + meta_len]);
        assert_eq!(meta_plain, meta.as_bytes());
        assert_eq!(header_len, 74 + meta_len);
        let base_seq = u32::from_le_bytes(p[58..62].try_into().unwrap());
        let last_seq = u32::from_le_bytes(p[62..66].try_into().unwrap());
        let trailing_len = u32::from_le_bytes(p[66..70].try_into().unwrap()) as usize;
        assert_eq!(trailing_len, p.len() - header_len);
        let mut pos = header_len;
        let mut seq = base_seq;
        let mut total_cipher = 0usize;
        while pos < p.len() {
            let len = u16::from_le_bytes(p[pos..pos + 2].try_into().unwrap()) as usize;
            let frame_seq = u32::from_le_bytes(p[pos + 2..pos + 6].try_into().unwrap());
            assert_eq!(frame_seq, seq);
            pos += 6 + len;
            total_cipher += len;
            seq += 1;
        }
        assert_eq!(pos, p.len());
        assert_eq!(seq - 1, last_seq);
        assert!(seq > base_seq);
        assert_eq!(total_cipher, trailing_len - 6 * (seq - base_seq) as usize);
        assert!(!body.is_empty());
    }
}
