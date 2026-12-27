//! 移植自 NeteaseCloudMusicApi 的 `module/login_cellphone.js`。
use crate::util::crypto::md5_hex;
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let captcha = query.truthy("captcha").map(str::to_string);
    let password = query
        .truthy("md5_password")
        .map(str::to_string)
        .unwrap_or_else(|| md5_hex(query.get("password").unwrap_or("")));
    let mut data = obj(json!({
        "type": "1",
        "https": "true",
        "phone": query.val("phone"),
        "countrycode": query.or("countrycode", json!("86")),
        "captcha": query.val("captcha"),
        "remember": "true",
        "secureCaptcha": query.or("sca", json!("")),
    }));
    if let Some(c) = captcha {
        data.insert("captcha".into(), Value::String(c));
    } else {
        data.insert("password".into(), Value::String(password));
    }
    let res = request
        .request("/api/w/login/cellphone", data, create_option(&query, "weapi"))
        .await?;
    if res.body.get("code").and_then(Value::as_i64) == Some(200) {
        let s = serde_json::to_string(&res.body)
            .unwrap_or_default()
            .replace("avatarImgId_str", "avatarImgIdStr");
        let mut body = match serde_json::from_str::<Value>(&s) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        };
        body.insert("cookie".into(), Value::String(res.cookie.join(";")));
        return Ok(Answer::new(200, Value::Object(body), res.cookie));
    }
    Ok(res)
}
