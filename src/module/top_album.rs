//! 移植自 NeteaseCloudMusicApi 的 `module/top_album.js`。
//! 新碟上架。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

/// 对应 JS `new Date().getFullYear()` / `getMonth() + 1`（按北京时间）。
fn year_month_now() -> (i64, i64) {
    let secs = (crate::util::index::now_ms() / 1000 + 8 * 3600) as i64;
    let days = secs.div_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m)
}
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let (year, month) = year_month_now();
    let data = obj(json!({
        "area": query.or("area", json!("ALL")),
        "limit": query.or("limit", json!(50)),
        "offset": query.or("offset", json!(0)),
        "type": query.or("type", json!("new")),
        "year": query.or("year", json!(year)),
        "month": query.or("month", json!(month)),
        "total": false,
        "rcmd": true,
    }));
    request
        .request(
            "/api/discovery/new/albums/area",
            data,
            create_option(&query, "weapi"),
        )
        .await
}
