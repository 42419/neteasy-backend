//! 移植自 NeteaseCloudMusicApi 的 `module/summary_annual.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{Map, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let year = query.js("year");
    let base = "/api/activity/summary/annual";
    let n = year.parse::<f64>().unwrap_or(f64::NAN);
    if n >= 2025.0 {
        let data = obj(json!({ "year": year }));
        return request.request(&format!("{base}/data/get"), data, create_option(&query, "")).await;
    }
    let key = if ["2017", "2018", "2019"].contains(&year.as_str()) { "userdata" } else { "data" };
    request
        .request(&format!("{base}/{year}/{key}"), Map::new(), create_option(&query, ""))
        .await
}
