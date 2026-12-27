//! 移植自 NeteaseCloudMusicApi 的 `module/comment_info_list.js`。
//! 批量查询资源的评论数。`ids`（或 `id`）是逗号分隔的资源 id，`type` 是资源类型（默认 0 歌曲）。
//!
//! 资源类型编号由 `resource_type` 表推出来：去掉前缀末尾的 `_`，取最后一段，
//! 和上游 `resourceTypeIdMap` 的做法一致（比如歌曲 `R_SO_4_` 对应 `4`）。
use crate::util::config::resource_type;
use crate::util::index::{js_string, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

fn resource_type_id(t: &str) -> Option<String> {
    resource_type(t).map(|prefix| prefix.trim_end_matches('_').rsplit('_').next().unwrap_or("").to_string())
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：String(query.ids || query.id || '').split(',').map(trim).filter(Boolean)
    let raw = query.truthy("ids").or(query.truthy("id")).unwrap_or("");
    let ids: Vec<&str> = raw.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    let data = obj(json!({
        // 上游：resourceTypeIdMap[String(query.type || 0)]；不认识的类型是 undefined，字段不出现
        "resourceType": resource_type_id(&js_string(&query.or("type", json!(0)))),
        "resourceIds": serde_json::to_string(&ids).unwrap_or_default(),
    }));
    request.request("/api/resource/commentInfo/list", data, create_option(&query, "weapi")).await
}
