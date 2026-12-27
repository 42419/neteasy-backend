//! 移植自 NeteaseCloudMusicApi 的 `module/weblog.js`。
use crate::util::index::{Data, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::Value;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：`query.data || {}`。
    // - JSON body 的原生对象（非 null 数组/对象）会作为请求对象发出并正常返回；
    // - 其余 truthy 值（query 字符串、JSON body 的字符串/数组/数字/true）会以原生类型
    //   传给 request，上游接口最终返回空字符串，Express `res.send('')` 输出空响应体；
    // - falsy 值回退到 `{}`。
    let data_value: Option<Value> = if let Some(v) = query.raw_body.get("data") {
        if crate::util::index::js_value_truthy(v) {
            Some(v.clone())
        } else {
            None
        }
    } else {
        query.truthy("data").map(|s| Value::String(s.to_string()))
    };
    if let Some(v) = &data_value {
        if let Value::Object(m) = v {
            let data: Data = m.clone();
            return request
                .request("/api/feedback/weblog", data, create_option(&query, "weapi"))
                .await;
        }
        // 非普通对象：对应上游请求返回空字符串。
        return Ok(Answer::new(200, Value::String(String::new()), vec![]));
    }
    request
        .request("/api/feedback/weblog", Data::new(), create_option(&query, "weapi"))
        .await
}
