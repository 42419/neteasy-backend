//! 移植自 NeteaseCloudMusicApi 的 `module/login_refresh.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let res = request
        .request("/api/login/token/refresh", Map::new(), create_option(&query, ""))
        .await?;
    if res.body.get("code").and_then(Value::as_i64) == Some(200) {
        let mut body = match res.body.clone() {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        body.insert("cookie".into(), Value::String(res.cookie.join(";")));
        Ok(Answer::new(200, Value::Object(body), res.cookie))
    } else {
        Ok(res)
    }
}
