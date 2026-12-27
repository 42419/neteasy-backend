//! 移植自 NeteaseCloudMusicApi 的 `module/vip_sign.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json};

fn code_is_200(body: &Value) -> bool {
    match body.get("code") {
        Some(Value::Number(n)) => n.as_f64() == Some(200.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok() == Some(200.0),
        _ => false,
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let task_sign = request
        .request("/api/vip-center-bff/task/sign", serde_json::Map::new(), create_option(&query, "weapi"))
        .await?;
    let sign_day_time = crate::util::index::now_ms() as u64;
    let checkin = request
        .request(
            "/api/vipnewcenter/app/level/user/checkin/history/detail",
            crate::util::index::obj(json!({ "signDayTime": sign_day_time, "type": 1 })),
            create_option(&query, "eapi"),
        )
        .await?;
    let signed = code_is_200(&task_sign.body) && code_is_200(&checkin.body);
    let body = json!({
        "code": 200,
        "taskSign": task_sign.body,
        "checkinDetail": checkin.body,
        "signed": signed,
        "message": if signed { "黑胶乐签打卡成功" } else { "黑胶乐签打卡失败" },
    });
    Ok(Answer::new(200, body, task_sign.cookie))
}
