//! 对应 NeteaseCloudMusicApi 的 `util/config.json`（`APP_CONF` 与 `resourceTypeMap`）。

use crate::util::index::{js_add, js_string, Query};
use serde_json::Value;

pub const API_DOMAIN: &str = "https://interface.music.163.com";
pub const EAPI_DOMAIN: &str = "https://interfacepc.music.163.com";
pub const XEAPI_DOMAIN: &str = "https://interface3.music.163.com";
pub const NEAPI_DOMAIN: &str = "https://interface3.music.163.com";
pub const DOMAIN: &str = "https://music.163.com";
/// 听歌打点（scrobble）用的客户端日志域名，对应上游 `APP_CONF.clDomian`
pub const CL_DOMAIN: &str = "https://clientlog.music.163.com";
/// NCBL 日志上报域名（上游 `APP_CONF.clDomian3`）
pub const CL_DOMAIN3: &str = "https://clientlog3.music.163.com";

/// 对应 `APP_CONF.encrypt`：为 true 时默认加密方式是 eapi，否则是明文 api。
pub const ENCRYPT: bool = true;
/// 对应 `APP_CONF.encryptResponse`：是否让服务器返回加密的响应体（`e_r`）。
pub const ENCRYPT_RESPONSE: bool = false;

/// 对应 `resourceTypeMap`（评论资源类型映射）
pub fn resource_type(t: &str) -> Option<&'static str> {
    Some(match t {
        "0" => "R_SO_4_",
        "1" => "R_MV_5_",
        "2" => "A_PL_0_",
        "3" => "R_AL_3_",
        "4" => "A_DJ_1_",
        "5" => "R_VI_62_",
        "6" => "A_EV_2_",
        "7" => "A_DR_14_",
        _ => return None,
    })
}

/// 对应 JS 的 `resourceTypeMap[value]`（缺失值视为 `undefined`）。
pub fn resource_type_of_value(v: Option<&Value>) -> Option<&'static str> {
    let key = v.map(js_string).unwrap_or_else(|| "undefined".to_string());
    resource_type(&key)
}

/// 对应 `resourceTypeMap[query.type]`，保留 JSON 原生类型与属性键转换语义。
pub fn query_resource_type(query: &Query) -> Option<&'static str> {
    let v = query.value("type");
    resource_type_of_value(v.as_ref())
}

/// 对应 `resourceTypeMap[query.type || 0]`。
pub fn query_resource_type_or_zero(query: &Query) -> Option<&'static str> {
    let v = query.or("type", Value::from(0));
    resource_type_of_value(Some(&v))
}

/// 对应 `resourceTypeMap[query.type] + query.<id_key>`（JS 加法语义）。
pub fn resource_thread_id(query: &Query, rtype: Option<&'static str>, id_key: &str) -> Value {
    let prefix = rtype.map(|s| Value::String(s.to_string()));
    let id = query.value(id_key);
    js_add(prefix.as_ref(), id.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resource_type_lookup_matches_js_bracket_access() {
        let mut q = Query::default();
        q.raw_body.insert("type".into(), json!(false));
        assert_eq!(query_resource_type_or_zero(&q), Some("R_SO_4_"));
        q.raw_body.insert("type".into(), json!(null));
        assert_eq!(query_resource_type_or_zero(&q), Some("R_SO_4_"));
        q.raw_body.insert("type".into(), json!(6));
        assert_eq!(query_resource_type(&q), Some("A_EV_2_"));
        assert_eq!(query_resource_type_or_zero(&q), Some("A_EV_2_"));
        q.raw_body.insert("type".into(), json!([]));
        assert_eq!(query_resource_type(&q), None);
    }

    #[test]
    fn resource_thread_id_follows_js_addition() {
        let mut q = Query::default();
        q.raw_body.insert("id".into(), json!(123));
        assert_eq!(resource_thread_id(&q, None, "id"), Value::Null);
        q.raw_body.insert("type".into(), json!(null));
        assert_eq!(resource_thread_id(&q, None, "id"), Value::Null);
        q.raw_body.insert("sid".into(), json!("S"));
        let rtype = query_resource_type_or_zero(&q);
        assert_eq!(rtype, Some("R_SO_4_"));
        assert_eq!(resource_thread_id(&q, rtype, "sid"), json!("R_SO_4_S"));
        q.raw_body.shift_remove("id");
        q.params.insert("id".into(), "123".into());
        assert_eq!(resource_thread_id(&q, None, "id"), json!("undefined123"));
    }
}
