//! 移植自 NeteaseCloudMusicApi 的 `module/eapi_decrypt.js`。
use crate::util::crypto::{eapi_req_decrypt, eapi_res_decrypt};
use crate::util::index::{js_value_truthy, Query};
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json};

pub async fn handle(query: Query, _request: &Request) -> AnswerResult {
    let Some(hex_value) = query.value("hexString") else {
        return Ok(Answer::new(
            400,
            json!({ "code": 400, "message": "hex string is required" }),
            vec![],
        ));
    };
    if !js_value_truthy(&hex_value) {
        return Ok(Answer::new(
            400,
            json!({ "code": 400, "message": "hex string is required" }),
            vec![],
        ));
    }
    let Value::String(hex_string) = hex_value else {
        // 上游非字符串 hexString 调用 .replace 抛 TypeError，未捕获，对外表现为 404。
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let is_req = match query.raw_body.get("isReq") {
        Some(Value::String(s)) => s != "false",
        Some(_) => true,
        None => query.get("isReq") != Some("false"),
    };
    let pure: String = hex_string.chars().filter(|c| !c.is_whitespace()).collect();
    if is_req {
        match eapi_req_decrypt(&pure) {
            Ok(mut v) => {
                crate::util::index::js_normalize_json(&mut v);
                Ok(Answer::new(200, json!({ "code": 200, "data": v }), vec![]))
            }
            Err(_) => Err(Answer::new(404, Value::Null, vec![])),
        }
    } else {
        // eapiResDecrypt 内部 catch 全部异常返回 null；CryptoJS Hex.parse 对非法字符宽容
        let digits: Vec<u8> = pure
            .bytes()
            .filter(|b| b.is_ascii_hexdigit())
            .map(|b| match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => 0,
            })
            .collect();
        let mut bytes = Vec::with_capacity(digits.len() / 2);
        for c in digits.chunks(2) {
            if let [a, b] = c {
                bytes.push((a << 4) | b);
            }
        }
        let mut value = eapi_res_decrypt(&bytes, false).unwrap_or(Value::Null);
        crate::util::index::js_normalize_json(&mut value);
        Ok(Answer::new(200, json!({ "code": 200, "data": value }), vec![]))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn non_string_hex_string_is_unhandled_404_like_upstream() {
        let request = Request::new(std::env::temp_dir().join("neteasy-eapi-decrypt-test"));
        let mut query = Query::default();
        query.raw_body.insert("hexString".into(), json!(123));
        let result = handle(query, &request).await;
        assert!(matches!(result, Err(answer) if answer.status == 500 && answer.body.is_null()));
    }
}
