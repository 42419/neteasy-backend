//! `/register/checktoken/android`：获取易盾 Android 渠道 checkToken（r=5）。
use crate::util::anticheat;
use crate::util::index::Query;
use crate::util::request::AnswerResult;
use crate::util::request::{Answer, Request};
use serde_json::json;

pub async fn handle(query: Query, _request: &Request) -> AnswerResult {
    let force = matches!(query.get("refresh"), Some("true" | "1"));
    match anticheat::get_android_dt(force).await {
        Ok(dt) => {
            let token = anticheat::build_android_token(&dt);
            Ok(Answer::new(
                200,
                json!({ "code": 200, "r": 5, "dt": dt, "checkToken": token }),
                vec![],
            ))
        }
        Err(error) => Ok(Answer::new(
            502,
            json!({ "code": 502, "msg": error }),
            vec![],
        )),
    }
}
