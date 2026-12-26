//! 移植自 NeteaseCloudMusicApi 的 `module/djRadio_top.js`。
use crate::util::index::{data, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = data(json!({
        "djRadioId": query.truthy("djRadioId").map(|s| Value::String(s.into())).unwrap_or(Value::Null),
        "sortIndex": query.or("sortIndex", json!(1)),
        "dataGapDays": query.or("dataGapDays", json!(7)),
        "dataType": query.or("dataType", json!(3)),
    }));
    request
        .request("/api/expert/worksdata/works/top/get", data, create_option(&query, ""))
        .await
}
