//! 移植自 NeteaseCloudMusicApi 的 `module/listen_data_year_report.js`。
//! 年度听歌报告。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({}));
    request.request("/api/content/activity/listen/data/year/report", data, create_option(&query, "")).await
}
