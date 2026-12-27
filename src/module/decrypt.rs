//! 移植自 NeteaseCloudMusicApi 的 `module/decrypt.js`。
use crate::util::crypto::{aes_ecb_decrypt, eapi_req_decrypt, eapi_res_decrypt, xeapi_res_decrypt};
use crate::util::index::{js_value_truthy, Query};
use crate::util::request::{Answer, AnswerResult, Request};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

const LINUXAPI_KEY: &[u8] = b"rFgB&h#%2?^eDg:Q";

fn strip_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

enum Outcome {
    Value(Value),
    BadRequest(String),
}

/// 模拟 CryptoJS.enc.Hex.parse：只取合法十六进制字符并两两成字节（奇数丢弃末尾）。
fn lenient_hex(s: &str) -> Vec<u8> {
    let digits: Vec<u8> = s
        .bytes()
        .filter(|b| b.is_ascii_hexdigit())
        .map(|b| match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => 0,
        })
        .collect();
    let mut out = Vec::with_capacity(digits.len() / 2);
    for c in digits.chunks(2) {
        if let [a, b] = c {
            out.push((a << 4) | b);
        }
    }
    out
}

fn lenient_base64(s: &str) -> Vec<u8> {
    // Node Buffer.from(str, 'base64') 会忽略非 base64 字符并容错 padding
    let normalized = s.replace('-', "+").replace('_', "/");
    let cleaned: String = normalized
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
        .collect();
    let no_pad = cleaned.trim_end_matches('=');
    STANDARD.decode(no_pad).unwrap_or_default()
}


/// 近似 V8 `JSON.parse`：至少保证空字符串时的错误文案和 Node 一致。
fn js_json_parse(text: &str) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Err("Unexpected end of JSON input".into());
    }
    serde_json::from_str::<Value>(text).map_err(|e| e.to_string())
}

pub async fn handle(query: Query, _request: &Request) -> AnswerResult {
    let crypto = query.truthy("crypto").unwrap_or("eapi");
    // 上游：query.data || query.hexString || ''，保留原始 JSON 类型。
    let data_value = match query.value("data") {
        Some(v) if js_value_truthy(&v) => v,
        _ => match query.value("hexString") {
            Some(v) if js_value_truthy(&v) => v,
            _ => Value::String(String::new()),
        },
    };
    if !js_value_truthy(&data_value) {
        return Ok(Answer::new(
            400,
            json!({ "code": 400, "message": "data is required" }),
            vec![],
        ));
    }
    // 上游是 `query.isReq !== 'false'` 严格比较：JSON body 的 false 布尔值不等于字符串 'false'
    let is_req = match query.raw_body.get("isReq") {
        Some(Value::String(s)) => s != "false",
        Some(_) => true,
        None => query.get("isReq") != Some("false"),
    };
    let outcome: Result<Outcome, String> = (|| {
        let data_str = match &data_value {
            Value::String(s) => Some(s.as_str()),
            _ => None,
        };
        match crypto {
            "eapi" => {
                let Some(data) = data_str else {
                    return Err("data.replace is not a function".into());
                };
                let pure = strip_ws(data);
                if is_req {
                    eapi_req_decrypt(&pure)
                        .map(Outcome::Value)
                        .map_err(|e| e.to_string())
                } else {
                    // eapiResDecrypt 内部 catch 所有异常并返回 null，因此非法 hex 也是 200 + null
                    let bytes = lenient_hex(&pure);
                    Ok(Outcome::Value(eapi_res_decrypt(&bytes, false).unwrap_or(Value::Null)))
                }
            }
            "weapi" => {
                if is_req {
                    return Ok(Outcome::BadRequest(
                        "weapi 请求解密需要 RSA 私钥，暂不支持；仅支持 weapi 返回数据解密（e_r=true 时与 eapi 相同）"
                            .into(),
                    ));
                }
                let Some(data) = data_str else {
                    return Err("data.replace is not a function".into());
                };
                let pure = strip_ws(data);
                let bytes = lenient_hex(&pure);
                Ok(Outcome::Value(eapi_res_decrypt(&bytes, false).unwrap_or(Value::Null)))
            }
            "linuxapi" => {
                if is_req {
                    let Some(data) = data_str else {
                        return Err("data.replace is not a function".into());
                    };
                    let pure = strip_ws(data);
                    let raw = lenient_hex(&pure);
                    // CryptoJS 对非 16 字节倍数/非法密文不会抛异常，而是得到空文本；
                    // 随后 JSON.parse('') 抛 `Unexpected end of JSON input`。
                    let text = if raw.is_empty() || !raw.len().is_multiple_of(16) {
                        String::new()
                    } else {
                        aes_ecb_decrypt(LINUXAPI_KEY, &raw)
                            .ok()
                            .map(|d| String::from_utf8_lossy(&d).into_owned())
                            .unwrap_or_default()
                    };
                    Ok(Outcome::Value(
                        js_json_parse(&text).map_err(|e| e.to_string())?,
                    ))
                } else {
                    Ok(Outcome::Value(match &data_value {
                        Value::String(data) => {
                            js_json_parse(data).map_err(|e| e.to_string())?
                        }
                        other => other.clone(),
                    }))
                }
            }
            "xeapi" => {
                if is_req {
                    return Ok(Outcome::BadRequest(
                        "xeapi 请求解密涉及 X25519 ECDH 密钥交换，流程复杂，暂不支持；仅支持 xeapi 返回数据解密"
                            .into(),
                    ));
                }
                let Some(data) = data_str else {
                    // Node Buffer.from(non-string, 'base64') 抛 TypeError
                    return Err("The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object".into());
                };
                let raw = lenient_base64(&strip_ws(data));
                Ok(Outcome::Value(
                    xeapi_res_decrypt(&raw).map_err(|e| e.to_string())?,
                ))
            }
            "api" => Ok(Outcome::Value(match &data_value {
                Value::String(data) => js_json_parse(data).map_err(|e| e.to_string())?,
                other => other.clone(),
            })),
            other => Ok(Outcome::BadRequest(format!("未知加密方式: {other}"))),
        }
    })();
    match outcome {
        Ok(Outcome::BadRequest(msg)) => Ok(Answer::new(
            400,
            json!({ "code": 400, "message": msg }),
            vec![],
        )),
        Ok(Outcome::Value(mut v)) => {
            crate::util::index::js_normalize_json(&mut v);
            Ok(Answer::new(200, json!({ "code": 200, "data": v }), vec![]))
        }
        Err(e) => Ok(Answer::new(
            400,
            json!({ "code": 400, "message": format!("解密失败: {e}") }),
            vec![],
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::crypto::{EAPI_KEY, aes_ecb_encrypt};

    fn eapi_req_hex(plain: &[u8]) -> String {
        let raw = aes_ecb_encrypt(EAPI_KEY, plain).expect("encrypt");
        hex::encode(raw)
    }

    async fn decrypt_query(data: String) -> crate::util::request::Answer {
        let request = Request::new(std::env::temp_dir().join("neteasy-decrypt-test"));
        let mut query = Query::default();
        query.params.insert("crypto".into(), "eapi".into());
        query.params.insert("data".into(), data);
        handle(query, &request).await.expect("handler returns Answer")
    }

    #[tokio::test]
    async fn eapi_req_malformed_utf8_returns_cryptojs_error() {
        let data = eapi_req_hex(&[0xff, 0xfe, 0x80]);
        let answer = decrypt_query(data).await;
        assert_eq!(answer.status, 400);
        assert_eq!(answer.body["message"], "解密失败: Malformed UTF-8 data");
    }

    #[tokio::test]
    async fn eapi_req_invalid_padding_and_invalid_utf8_match_cryptojs() {
        // 16 字节明文块 0xff*15+0x05：CryptoJS 盲减 5 字节后剩余 0xff*11，Utf8 解码抛错
        let answer = decrypt_query("188B2F22C9783C16724994C870C25BE5".into()).await;
        assert_eq!(answer.status, 400);
        assert_eq!(answer.body["message"], "解密失败: Malformed UTF-8 data");
    }

    #[tokio::test]
    async fn eapi_req_regex_does_not_cross_line_terminators() {
        let data = eapi_req_hex(
            b"\n-36cd479b6b5-{\"a\":1}-36cd479b6b5-sign",
        );
        let answer = decrypt_query(data).await;
        assert_eq!(answer.status, 200);
        assert_eq!(answer.body["data"]["url"], "");
        assert_eq!(answer.body["data"]["data"], json!({"a": 1}));

        let data = eapi_req_hex(
            b"a\nb-36cd479b6b5-{\"a\":1}-36cd479b6b5-sign",
        );
        let answer = decrypt_query(data).await;
        assert_eq!(answer.body["data"]["url"], "b");
        assert_eq!(answer.body["data"]["data"], json!({"a": 1}));

        let data = eapi_req_hex(
            b"x-36cd479b6b5-{\"a\":1}\n-36cd479b6b5-y",
        );
        let answer = decrypt_query(data).await;
        assert_eq!(answer.status, 200);
        assert_eq!(answer.body["data"], Value::Null);
    }

    #[tokio::test]
    async fn linuxapi_invalid_hex_matches_cryptojs_empty_plaintext_error() {
        let request = Request::new(std::env::temp_dir().join("neteasy-decrypt-test"));
        let mut query = Query::default();
        query.params.insert("crypto".into(), "linuxapi".into());
        query.params.insert("data".into(), "00".into());
        let answer = handle(query, &request).await.expect("handler returns Answer");
        assert_eq!(answer.status, 400);
        assert_eq!(answer.body["message"], "解密失败: Unexpected end of JSON input");
    }

    #[tokio::test]
    async fn unknown_crypto_message_matches_upstream() {
        let request = Request::new(std::env::temp_dir().join("neteasy-decrypt-test"));
        let mut query = Query::default();
        query.params.insert("crypto".into(), "unknown".into());
        query.params.insert("data".into(), "{}".into());
        let answer = handle(query, &request).await.expect("handler returns Answer");
        assert_eq!(answer.body["message"], "未知加密方式: unknown");
    }

    #[tokio::test]
    async fn non_string_data_matches_upstream_branches() {
        let request = Request::new(std::env::temp_dir().join("neteasy-decrypt-test"));
        // eapi 等需要 .replace 的方式：数字输入 -> 400 解密失败
        let mut query = Query::default();
        query.params.insert("crypto".into(), "eapi".into());
        query.raw_body.insert("crypto".into(), json!("eapi"));
        query.raw_body.insert("data".into(), json!(123));
        let answer = handle(query, &request).await.expect("handler returns Answer");
        assert_eq!(answer.status, 400);
        assert_eq!(answer.body["message"], "解密失败: data.replace is not a function");

        // api / linuxapi(isReq=false) 非字符串原样返回 200
        let mut query = Query::default();
        query.params.insert("crypto".into(), "api".into());
        query.raw_body.insert("crypto".into(), json!("api"));
        query.raw_body.insert("data".into(), json!(123));
        let answer = handle(query, &request).await.expect("handler returns Answer");
        assert_eq!(answer.status, 200);
        assert_eq!(answer.body["data"], json!(123));

        let mut query = Query::default();
        query.params.insert("crypto".into(), "linuxapi".into());
        query.raw_body.insert("crypto".into(), json!("linuxapi"));
        query.raw_body.insert("data".into(), json!(123));
        query.raw_body.insert("isReq".into(), json!("false"));
        let answer = handle(query, &request).await.expect("handler returns Answer");
        assert_eq!(answer.status, 200);
        assert_eq!(answer.body["data"], json!(123));

        // xeapi 非字符串 Buffer.from 抛错 -> 400
        let mut query = Query::default();
        query.params.insert("crypto".into(), "xeapi".into());
        query.raw_body.insert("crypto".into(), json!("xeapi"));
        query.raw_body.insert("data".into(), json!(true));
        query.raw_body.insert("isReq".into(), json!("false"));
        let answer = handle(query, &request).await.expect("handler returns Answer");
        assert_eq!(answer.status, 400);
        assert!(answer.body["message"]
            .as_str()
            .unwrap()
            .starts_with("解密失败: The first argument"));
    }

}
