//! 移植自 NeteaseCloudMusicApi 的 `module/login.js`。
use crate::util::crypto::md5_hex;
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};

fn replace_avatar_key(v: Value) -> Value {
    let s = serde_json::to_string(&v).unwrap_or_default().replace("avatarImgId_str", "avatarImgIdStr");
    serde_json::from_str(&s).unwrap_or(Value::Null)
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let password = query
        .truthy("md5_password")
        .map(str::to_string)
        .unwrap_or_else(|| md5_hex(query.get("password").unwrap_or("")));
    let data = obj(json!({
        "type": "0",
        "https": "true",
        "username": query.val("email"),
        "password": password,
        "rememberLogin": "true",
    }));
    let res = request.request("/api/w/login", data, create_option(&query, "")).await?;
    if res.body.get("code").and_then(Value::as_i64) == Some(502) {
        return Ok(Answer::new(
            200,
            json!({ "msg": "账号或密码错误", "code": 502, "message": "账号或密码错误" }),
            vec![],
        ));
    }
    if res.body.get("code").and_then(Value::as_i64) == Some(200) {
        let mut body = match replace_avatar_key(res.body) {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        body.insert("cookie".into(), Value::String(res.cookie.join(";")));
        return Ok(Answer::new(200, Value::Object(body), res.cookie));
    }
    Ok(res)
}
