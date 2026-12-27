//! 对应 NeteaseCloudMusicApi 的 `util/option.js`：单次请求的选项。

use super::index::{cookie_to_json, has_cookie, Cookie, Query};
use indexmap::IndexMap;
use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub crypto: String,
    pub cookie: Cookie,
    pub ua: String,
    pub real_ip: String,
    /// 服务器看到的客户端地址（上游的 `options.ip`）
    pub ip: String,
    /// 是否使用随机中国 IP 填充 X-Real-IP：`None` 表示未指定，沿用服务器的默认设置
    pub random_cn_ip: Option<bool>,
    pub e_r: Option<Value>,
    pub domain: String,
    /// 反作弊模式：none/web/android/random/fixed（由 query.anticheat 覆盖 endpoint 默认值）
    pub anticheat: String,
    pub check_token: String,
    /// 额外请求头（上游 `options.headers`）
    pub headers: IndexMap<String, String>,
    pub timeout_ms: u64,
    /// neapi 遇到 777/999 时是否已经刷新配置并重试过
    pub neapi_retried: bool,
    /// 上游 `query.proxy`（HTTP(S) 代理地址；PAC 暂不支持）
    pub proxy: String,
}

/// 对应 `createOption(query, crypto = '', checkToken = false)`
pub fn create_option(query: &Query, crypto: &str) -> Options {
    create_option_with(query, crypto, "")
}

pub fn create_option_with(query: &Query, crypto: &str, endpoint_mode: &str) -> Options {
    let crypto = query.truthy("crypto").unwrap_or(crypto).to_string();
    let header_cookie = query.header_cookie();
    let cookie = if has_cookie(&query.cookie) {
        query.cookie.clone()
    } else if !header_cookie.is_empty() {
        cookie_to_json(&header_cookie)
    } else {
        std::env::var("NETEASE_COOKIE")
            .map(|c| cookie_to_json(&c))
            .unwrap_or_default()
    };
    // 对应上游 option.js 的 ENABLE_RANDOM_CN_IP 判定：
    // 环境变量开启时只有显式 "false"/false 关闭；否则只有显式 "true"/true 开启。
    let env_random = std::env::var("ENABLE_RANDOM_CN_IP").as_deref() == Ok("true");
    let random_cn_ip = if env_random {
        query.get("randomCNIP") != Some("false")
    } else {
        matches!(query.get("randomCNIP"), Some("true"))
    };
    Options {
        crypto,
        cookie,
        ua: query.truthy("ua").unwrap_or("").to_string(),
        real_ip: query.truthy("realIP").unwrap_or("").to_string(),
        ip: query.ip.clone(),
        random_cn_ip: Some(random_cn_ip),
        e_r: query.truthy("e_r").map(|s| Value::String(s.to_string())),
        domain: query.truthy("domain").unwrap_or("").to_string(),
        // resolveMode: undefined/null/'' 使用端点默认值，其余值按 String 转换后校验
        anticheat: query
            .option_string("anticheat")
            .unwrap_or_else(|| endpoint_mode.to_string()),
        // 上游 fixed 模式要求原始 query.checkToken 是非空字符串（JSON number/bool/null 都不行）
        check_token: query.strict_string("checkToken").unwrap_or("").to_string(),
        headers: query.headers.clone(),
        timeout_ms: query
            .get("timeout")
            .and_then(|t| t.parse().ok())
            .unwrap_or(0),
        neapi_retried: false,
        proxy: query.truthy("proxy").unwrap_or("").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::index::js_string;
    use serde_json::json;

    fn raw_query(key: &str, value: Value) -> Query {
        let mut q = Query::default();
        q.params.insert(key.into(), js_string(&value));
        q.raw_body.insert(key.into(), value);
        q
    }

    #[test]
    fn anticheat_mode_matches_resolve_mode() {
        for (raw, want) in [
            (json!(null), "android"),
            (json!(""), "android"),
            (json!("web"), "web"),
            (json!("fixed"), "fixed"),
            (json!(0), "0"),
            (json!(false), "false"),
            (json!("none"), "none"),
        ] {
            let q = raw_query("anticheat", raw.clone());
            let o = create_option_with(&q, "eapi", "android");
            assert_eq!(o.anticheat, want, "anticheat={raw}");
        }
        let q = Query::default();
        assert_eq!(
            create_option_with(&q, "eapi", "android").anticheat,
            "android"
        );
    }

    #[test]
    fn check_token_requires_original_string_type() {
        for (raw, want) in [
            (json!("tok"), "tok"),
            (json!(""), ""),
            (json!(123), ""),
            (json!(true), ""),
            (json!(false), ""),
            (json!(null), ""),
            (json!({}), ""),
        ] {
            let q = raw_query("checkToken", raw.clone());
            let o = create_option_with(&q, "eapi", "android");
            assert_eq!(o.check_token, want, "checkToken={raw}");
        }
        let mut q = Query::default();
        q.params.insert("checkToken".into(), "paramtok".into());
        assert_eq!(
            create_option_with(&q, "eapi", "android").check_token,
            "paramtok"
        );
    }

    #[tokio::test]
    async fn fixed_requires_nonempty_string_check_token() {
        let q = raw_query("anticheat", json!("fixed"));
        let q = {
            let mut raw = Query {
                raw_body: q.raw_body,
                params: q.params,
                ..Default::default()
            };
            raw.raw_body.insert("checkToken".into(), json!(123));
            raw.params.insert("checkToken".into(), "123".into());
            raw
        };
        let o = create_option_with(&q, "eapi", "android");
        let err = crate::util::anticheat::get_token(&o.anticheat, &o.check_token)
            .await
            .unwrap_err();
        assert_eq!(err.status, 400);
        assert_eq!(err.body["msg"], "anticheat=fixed requires checkToken");
    }
}
