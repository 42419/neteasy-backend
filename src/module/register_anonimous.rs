//! 移植自 NeteaseCloudMusicApi 的 `module/register_anonimous.js`。
use crate::util::index::{generate_device_id, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use base64::{engine::general_purpose::STANDARD, Engine};
use md5::{Digest, Md5};
use serde_json::{json, Value};

const ID_XOR_KEY_1: &[u8] = b"3go8&$8*3*3h0k(2)2";

fn to_base64_url(bytes: &[u8]) -> String {
    STANDARD
        .encode(bytes)
        .replace('+', "-")
        .replace('/', "_")
}

fn cloudmusic_dll_encode_id(id: &str) -> String {
    let xored: Vec<u8> = id
        .bytes()
        .enumerate()
        .map(|(i, b)| b ^ ID_XOR_KEY_1[i % ID_XOR_KEY_1.len()])
        .collect();
    to_base64_url(&Md5::digest(&xored))
}

/// 游客 cookie：每次调用生成新的 deviceId，参数使用 URL 安全 Base64（保留 padding）。
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let device_id = generate_device_id();
    let encoded = to_base64_url(
        format!("{} {}", device_id, cloudmusic_dll_encode_id(&device_id)).as_bytes(),
    );
    let data = obj(json!({ "username": encoded }));
    let result = request
        .request(
            "/api/register/anonimous",
            data,
            create_option(&query, "eapi"),
        )
        .await?;
    if result.body.get("code").and_then(Value::as_i64) == Some(200) {
        let mut body = result.body.clone();
        body["cookie"] = Value::String(result.cookie.join(";"));
        return Ok(Answer::new(200, body, result.cookie));
    }
    Ok(result)
}
