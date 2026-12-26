//! `/playlist/cover/update`：上传并更新歌单封面。
use crate::util::index::{obj, Query};
use crate::util::request::{Answer, AnswerResult, Request};
use crate::util::option::create_option;
use crate::util::upload::upload_image;
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    if query.file("imgFile").is_none() {
        return Ok(Answer::new(
            400,
            json!({ "code": 400, "msg": "imgFile is required" }),
            vec![],
        ));
    }
    let upload_info = upload_image(&query, request).await?;
    let res = request
        .request(
            "/api/playlist/cover/update",
            obj(json!({
                "id": query.get("id"),
                "coverImgId": upload_info["imgId"],
            })),
            create_option(&query, "weapi"),
        )
        .await?;
    let mut data = upload_info.as_object().cloned().unwrap_or_default();
    if let Some(extra) = res.body.as_object() {
        for (k, v) in extra {
            data.insert(k.clone(), v.clone());
        }
    }
    Ok(Answer::new(
        200,
        json!({ "code": 200, "data": Value::Object(data) }),
        vec![],
    ))
}
