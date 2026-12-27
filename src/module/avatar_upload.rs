//! `/avatar/upload`：上传用户头像并提交头像 ID。
use crate::util::index::Query;
use crate::util::request::{AnswerResult, Request};
use crate::util::option::create_option;
use crate::util::upload::upload_image;
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let upload_info = upload_image(&query, request).await?;
    let mut data = serde_json::Map::new();
    if let Some(v) = upload_info.get("imgId") {
        data.insert("imgid".into(), v.clone());
    }
    let res = request
        .request("/api/user/avatar/upload/v1", data, create_option(&query, ""))
        .await?;
    let mut data = upload_info.as_object().cloned().unwrap_or_default();
    if let Some(extra) = res.body.as_object() {
        for (k, v) in extra {
            data.insert(k.clone(), v.clone());
        }
    }
    Ok(crate::util::request::Answer::new(
        200,
        json!({ "code": 200, "data": Value::Object(data) }),
        vec![],
    ))
}
