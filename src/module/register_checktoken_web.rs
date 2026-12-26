//! `/register/checktoken/web`：获取易盾 Web 渠道 checkToken（r=1）。
use crate::util::anticheat;
use crate::util::index::Query;
use crate::util::request::AnswerResult;
use crate::util::request::{Answer, Request};
use serde_json::json;

pub async fn handle(query: Query, _request: &Request) -> AnswerResult {
    let force = matches!(query.get("refresh"), Some("true" | "1"));
    match anticheat::get_web_d(force).await {
        Ok(d) => {
            let token = anticheat::build_web_token(&d);
            Ok(Answer::new(
                200,
                json!({ "code": 200, "r": 1, "d": d, "checkToken": token }),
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
