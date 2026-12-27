//! 移植自 NeteaseCloudMusicApi 的 `module/rep_ugc_exam_question_single_get.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    if query.truthy("examType").is_none() || query.truthy("taskId").is_none() {
        return Err(Answer::new(400, json!({ "code": 400, "message": "参数不足" }), vec![]));
    }
    let data = obj(json!({
        "examType": query.val("examType"),
        "taskId": query.val("taskId"),
    }));
    request.request("/api/rep/ugc/exam/question/single/get", data, create_option(&query, "eapi")).await
}
