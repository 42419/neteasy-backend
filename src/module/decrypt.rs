//! 移植自 NeteaseCloudMusicApi 的 `module/decrypt.js`。
use crate::util::crypto::{aes_ecb_decrypt, eapi_req_decrypt, eapi_res_decrypt, xeapi_res_decrypt};
use crate::util::index::Query;
use crate::util::request::{Answer, AnswerResult, Request};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

const LINUXAPI_KEY: &[u8] = b"rFgB&h#%2?^eDg:Q";

fn strip_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

pub async fn handle(query: Query, _request: &Request) -> AnswerResult {
    let crypto = query.get("crypto").filter(|s| !s.is_empty()).unwrap_or("eapi");
    let data = query
        .get("data")
        .filter(|s| !s.is_empty())
        .or_else(|| query.get("hexString").filter(|s| !s.is_empty()))
        .unwrap_or("");
    let is_req = query.get("isReq") != Some("false");
    if data.is_empty() {
        return Ok(Answer::new(400, json!({ "code": 400, "message": "data is required" }), vec![]));
    }
    let outcome: Result<Value, String> = (|| match crypto {
        "eapi" => {
            let pure = strip_ws(data);
            if is_req {
                eapi_req_decrypt(&pure).map_err(|e| e.to_string())
            } else {
                Ok(eapi_res_decrypt(&hex::decode(&pure).map_err(|e| e.to_string())?, false).unwrap_or(Value::Null))
            }
        }
        "weapi" => {
            if is_req {
                return Ok(json!({
                    "error": "weapi 请求解密需要 RSA 私钥，暂不支持；仅支持 weapi 返回数据解密（e_r=true 时与 eapi 相同）"
                }));
            }
            let pure = strip_ws(data);
            Ok(eapi_res_decrypt(&hex::decode(&pure).map_err(|e| e.to_string())?, false).unwrap_or(Value::Null))
        }
        "linuxapi" => {
            if is_req {
                let pure = strip_ws(data);
                let raw = hex::decode(&pure).map_err(|e| e.to_string())?;
                let dec = aes_ecb_decrypt(LINUXAPI_KEY, &raw).map_err(|e| e.to_string())?;
                let text = String::from_utf8(dec).map_err(|e| e.to_string())?;
                serde_json::from_str::<Value>(&text).map_err(|e| e.to_string())
            } else {
                serde_json::from_str::<Value>(data).map_err(|e| e.to_string())
            }
        }
        "xeapi" => {
            if is_req {
                return Ok(json!({
                    "error": "xeapi 请求解密涉及 X25519 ECDH 密钥交换，流程复杂，暂不支持；仅支持 xeapi 返回数据解密"
                }));
            }
            let raw = STANDARD.decode(strip_ws(data)).map_err(|e| e.to_string())?;
            xeapi_res_decrypt(&raw).map_err(|e| e.to_string())
        }
        "api" => serde_json::from_str::<Value>(data).map_err(|e| e.to_string()),
        other => Ok(json!({ "unknown": other })),
    })();
    match outcome {
        Ok(Value::Object(m)) if m.contains_key("error") => Ok(Answer::new(
            400,
            json!({ "code": 400, "message": m["error"].as_str().unwrap_or("") }),
            vec![],
        )),
        Ok(Value::Object(m)) if m.contains_key("unknown") => Ok(Answer::new(
            400,
            json!({ "code": 400, "message": format!("未知加密方式: {}", m["unknown"].as_str().unwrap_or("")) }),
            vec![],
        )),
        Ok(v) => Ok(Answer::new(200, json!({ "code": 200, "data": v }), vec![])),
        Err(e) => Ok(Answer::new(400, json!({ "code": 400, "message": format!("解密失败: {e}") }), vec![])),
    }
}
