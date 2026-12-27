//! 移植自 NeteaseCloudMusicApi 的 `module/user_cloud_detail.js`。
//! 云盘歌曲详情，`id` 用英文逗号分隔多个。
use crate::util::index::{obj, Query};
use crate::util::request::Answer;
use serde_json::Value;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：query.id.replace(/\s/g, '').split(',')；缺失/非字符串抛 TypeError，对外表现为 404。
    let Some(Value::String(raw)) = query.value("id") else {
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let compact: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    let ids: Vec<&str> = compact.split(',').collect();
    let data = obj(json!({ "songIds": ids }));
    request.request("/api/v1/cloud/get/byids", data, create_option(&query, "weapi")).await
}
