# 内容接口移植（461 个）

从 [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi) 4.42.1 移植了上游全部 **461 个** HTTP 接口（包含此前已分批完成的首页、个人页、播放页、关注页等接口）。第一批 116 个为常用核心音乐内容接口（歌曲、专辑、歌手、歌单、评论、MV、视频、搜索、榜单、推荐/相似/曲风/相关）；本轮补齐的剩余 200 个也已完成 1:1 逻辑移植。

约定与已有模块相同：一个接口一个文件（`src/module/<上游文件名>.rs`），路由仍按上游 `getModulesDefinitions` 的规则（文件名里的 `_` 换成 `/`），请求路径、加密方式和参数命名逐项对照上游源码。

## 验证方式

- **单元测试**：`src/module/mod.rs` 的 `port_cases()` 为 115 个走网络的新路由补了 122 组请求解密用例（weapi/eapi 解密后逐字段断言路径与参数，xeapi 断言路径与 C/S 字段）；另有 5 个特殊行为测试：
  - `/song/url/ncmget` 不发请求，直接返回 `{ code: 200, data: [] }`；
  - `/song/url` 按请求里的 `id` 顺序排序 `data`；
  - `/song/url/v1/302` 拿到真实 URL 时返回 302（`Location` 头），拿不到时回退到 `/song/enhance/player/url/v1`；
  - `/top/list` 传 `idx` 时按上游返回 500 提示。
- **静态检查**：`cargo fmt`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（119 个单元测试 + 8 个加密对拍测试）、`scripts/check_upstream_parity.py` 全部通过。
- **新增 200 个接口的对照**：`tests/new_module_cases.json` 保存了从上游 Node 版录制下来的 178 个新增模块的请求快照（路径、加密方式、请求参数），由单元测试自动逐项比对；反作弊 token、NCBL 加密、HTML 解析另有固定向量/结构测试。未进入快照的上传类、外部直连音频源、动态时间戳等模块主要按上游源码核对并补了点名行为测试，尚未与上游做全量参数级双端对拍。
- **游客联网抽检**：在能访问网易云服务器的环境中，对约 50 个只读路由以游客身份调用，以下接口返回业务 `code: 200`（抽查通过）：
  `/album/newest`、`/album/new`、`/album/list`、`/album/list/style`、`/artist/album`、`/artist/list`、`/artist/songs`、`/artist/detail/dynamic`、`/artist/fans`、`/artist/follow/count`、`/artist/mv`、`/artists`、`/comment/hot`、`/comment/playlist`、`/comment/dj`、`/comment/mv`、`/comment/video`、`/comment/default/text`、`/comment/hotwall/square/info`、`/mv/all`、`/mv/first`、`/mv/exclusive/rcmd`、`/mv/detail/info`、`/personalized/mv`、`/personalized/privatecontent`、`/personalized/privatecontent/list`、`/playlist/category/list`、`/playlist/detail/dynamic`、`/playlist/detail/rcmd/get`、`/playlist/highquality/tags`、`/song/url`、`/song/download/url`、`/song/music/detail`、`/song/simi/get`、`/song/copyright/rcmd`、`/song/url/ncmget`、`/search/suggest/pc`、`/search/hot/ids`、`/style/album`、`/top/album`、`/toplist/detail`、`/toplist/detail/v2`、`/related/allvideo`。
  `/song/url/v1/302` 的第一次下载地址请求在游客下无 URL，回退到 `/song/enhance/player/url/v1` 时触发 `-460` 风控，未能完成真实 302 的联网验证（302/回退逻辑有单元测试覆盖）。
- **游客 token 复核**：调用 `/register/anonimous` 获取 `MUSIC_A` 后重新对照 124 个只读路由，全部通过（广告、推荐、电台等随机内容差异除外）；其中 35 个原本无 token 返回 `301` 的接口在游客 token 下进入业务响应（`200` 或与上游一致的业务错误码），`/event`、`/music/first/listen/info` 也从 `301` 变为 `200`。`/user/cloud`、`/msg/forwards`、`/msg/notices`、`/musician/tasks*`、`/sati/resource/sub/list`、`/user/follow/mixed` 以及 `/yunbei/today`、`/listen/data/*` 等仍受真实登录限制；`/song/url/v1/302` 带游客 token 仍返回 `-460`。
- **写接口**：按约定只做了结构化测试，没有用任何账号联网调用。

## 已知限制 / 与上游的差异

- `/comment/add`、`/comment/reply`、`/comment`（`t=1/2`）按上游源码移植为 xeapi + checkToken v3，web/android 反作弊 token 已按上游实现；未联网验证写操作。
- `/song/url/match`（解灰）与 `/playlist/cover/update`（图片上传）已在后续批次中完成移植。
- CI 与对照脚本直接以 MFC-Creations/NeteaseCloudMusicApi 4.42.1 为参照；`known differences` 里只剩有意保留的 `register_xeapikey` 差异说明。
- PAC 代理（`query.proxy` 含 `pac`）尚未移植；标准 HTTP(S) 代理已支持。
- `/decrypt` 等接口遇到非法 JSON 时，HTTP 状态码和 `解密失败: ...` 前缀与上游一致，但底层 serde_json 错误文案可能与 Node V8 的 `error.message` 字面不同。
- 新路由暂未加入 `server.rs` 的 GET 响应缓存白名单（`CACHEABLE_ROUTES`），是否需要缓存后续按调用频率再定。
- `/playlist/import/name/task/create` 的默认歌单名完整模拟 `zh*` / `en-US` locale，其他 locale 回退为 en-US 格式。
- 超限 413 已改为 Express `finalhandler` 风格 HTML 错误页，但不包含 Node 运行时堆栈详情；畸形 JSON 同样返回 Express 默认风格 400 HTML 页，错误文案不完全等同于 V8 堆栈。
- 上游请求重定向超过 21 次时返回 502 `Maximum number of redirects exceeded`，与 axios/follow-redirects 保持一致。
- multipart 上传名为 `cookie` 的文件 part 已按上游优先级优先作为 cookie；文件对象提供 express-fileupload 对应的可枚举键 `name`、`data`、`size`、`encoding`、`truncated`、`mimetype`、`md5`，不包含运行时临时文件路径 `tempFilePath` 与函数 `mv`。

- `/weblog`、`/api` 与新增原生 JSON 透传模块（如 `song_chorus`、`voicelist_*`、`search_*`、`vip_timemachine`、`cloud_import`）在显式 `null`、数字/布尔参数下按上游保留原值；其余未逐项覆盖的模块若发现参数类型差异，仍以各上游 `module/*.js` 为准修正。
- `/decrypt` 与 `/eapi/decrypt` 对非字符串 `data`/`hexString` 按上游分别返回 400 或 404；`/decrypt` 非法 JSON 的底层错误文案仍可能与 Node V8 不完全一致。
- `/song/detail`、`/user/cloud/detail` 缺失或非字符串 `ids`/`id`，以及 `/playlist/track/add|delete`、`/playlist/tracks` 的非法 `ids`/`tracks` 会按上游抛错分支返回 404；`/playlist/track/add|delete` 的 falsy `ids` 会回退为空串。
- 畸形 `application/json` 请求体返回 Express 默认风格的 400 HTML 页（不含 Node 运行时堆栈详情）。
- 反作弊 `android`/`web` token 的铸造任务在独立 tokio 任务中执行，不随首个请求断开而取消。
- 未固定 Rust 编译器小版本；已修复 `manual_is_multiple_of` 以兼容 Rust 1.97.1+ 的 clippy。

## 本批接口清单（116 个）

### 歌曲 song（20）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/song/cloud/download` | eapi | 只读 | `module/song_cloud_download.js` |
| `/song/copyright/rcmd` | eapi | 只读 | `module/song_copyright_rcmd.js` |
| `/song/downlist` | eapi(默认) | 只读 | `module/song_downlist.js` |
| `/song/download/url` | eapi(默认) | 只读 | `module/song_download_url.js` |
| `/song/dynamic/cover` | eapi(默认) | 只读 | `module/song_dynamic_cover.js` |
| `/song/like` | eapi | 写 | `module/song_like.js` |
| `/song/like/check` | eapi(默认) | 只读 | `module/song_like_check.js` |
| `/song/lyrics/mark` | eapi(默认) | 只读 | `module/song_lyrics_mark.js` |
| `/song/lyrics/mark/add` | eapi(默认) | 写 | `module/song_lyrics_mark_add.js` |
| `/song/lyrics/mark/del` | eapi(默认) | 写 | `module/song_lyrics_mark_del.js` |
| `/song/lyrics/mark/user/page` | eapi(默认) | 只读 | `module/song_lyrics_mark_user_page.js` |
| `/song/monthdownlist` | eapi(默认) | 只读 | `module/song_monthdownlist.js` |
| `/song/music/detail` | eapi(默认) | 只读 | `module/song_music_detail.js` |
| `/song/order/update` | eapi(默认) | 写 | `module/song_order_update.js` |
| `/song/simi/get` | eapi | 只读 | `module/song_simi_get.js` |
| `/song/singledownlist` | eapi(默认) | 只读 | `module/song_singledownlist.js` |
| `/song/url` | eapi(默认) | 只读 | `module/song_url.js` |
| `/song/url/ncmget` | 本地 | 只读 | `module/song_url_ncmget.js` |
| `/song/url/v1/302` | eapi(默认) | 只读 | `module/song_url_v1_302.js` |
| `/song/wiki/info` | eapi | 只读 | `module/song_wiki_info.js` |

### 专辑 album（9）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/album/detail` | weapi | 只读 | `module/album_detail.js` |
| `/album/detail/dynamic` | weapi | 只读 | `module/album_detail_dynamic.js` |
| `/album/list` | weapi | 只读 | `module/album_list.js` |
| `/album/list/style` | weapi | 只读 | `module/album_list_style.js` |
| `/album/new` | weapi | 只读 | `module/album_new.js` |
| `/album/newest` | weapi | 只读 | `module/album_newest.js` |
| `/album/privilege` | eapi(默认) | 只读 | `module/album_privilege.js` |
| `/album/songsaleboard` | weapi | 只读 | `module/album_songsaleboard.js` |
| `/album/sub` | weapi | 写 | `module/album_sub.js` |

### 歌手 artist（15）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/artist/album` | weapi | 只读 | `module/artist_album.js` |
| `/artist/desc` | weapi | 只读 | `module/artist_desc.js` |
| `/artist/detail/dynamic` | eapi(默认) | 只读 | `module/artist_detail_dynamic.js` |
| `/artist/fans` | weapi | 只读 | `module/artist_fans.js` |
| `/artist/follow/count` | weapi | 只读 | `module/artist_follow_count.js` |
| `/artist/list` | weapi | 只读 | `module/artist_list.js` |
| `/artist/mv` | weapi | 只读 | `module/artist_mv.js` |
| `/artist/new/mv` | weapi | 只读 | `module/artist_new_mv.js` |
| `/artist/new/song` | weapi | 只读 | `module/artist_new_song.js` |
| `/artist/new/song/mv/list/v2` | eapi | 只读 | `module/artist_new_song_mv_list_v2.js` |
| `/artist/new/song/playall` | eapi | 只读 | `module/artist_new_song_playall.js` |
| `/artist/songs` | eapi(默认) | 只读 | `module/artist_songs.js` |
| `/artist/top/song` | weapi | 只读 | `module/artist_top_song.js` |
| `/artist/video` | weapi | 只读 | `module/artist_video.js` |
| `/artists` | weapi | 只读 | `module/artists.js` |

### 歌单 playlist（20）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/playlist/category/list` | eapi(默认) | 只读 | `module/playlist_category_list.js` |
| `/playlist/create` | weapi | 写 | `module/playlist_create.js` |
| `/playlist/delete` | weapi | 写 | `module/playlist_delete.js` |
| `/playlist/desc/update` | eapi(默认) | 写 | `module/playlist_desc_update.js` |
| `/playlist/detail/dynamic` | eapi(默认) | 只读 | `module/playlist_detail_dynamic.js` |
| `/playlist/detail/rcmd/get` | eapi(默认) | 只读 | `module/playlist_detail_rcmd_get.js` |
| `/playlist/highquality/tags` | weapi | 只读 | `module/playlist_highquality_tags.js` |
| `/playlist/import/name/task/create` | eapi(默认) | 写 | `module/playlist_import_name_task_create.js` |
| `/playlist/import/task/status` | eapi(默认) | 只读 | `module/playlist_import_task_status.js` |
| `/playlist/name/update` | eapi(默认) | 写 | `module/playlist_name_update.js` |
| `/playlist/order/update` | weapi | 写 | `module/playlist_order_update.js` |
| `/playlist/privacy` | eapi(默认) | 写 | `module/playlist_privacy.js` |
| `/playlist/subscribe` | eapi | 写 | `module/playlist_subscribe.js` |
| `/playlist/subscribers` | eapi(默认) | 只读 | `module/playlist_subscribers.js` |
| `/playlist/tags/update` | eapi(默认) | 写 | `module/playlist_tags_update.js` |
| `/playlist/track/add` | weapi | 写 | `module/playlist_track_add.js` |
| `/playlist/track/delete` | weapi | 写 | `module/playlist_track_delete.js` |
| `/playlist/update` | eapi(默认) | 写 | `module/playlist_update.js` |
| `/playlist/update/playcount` | eapi(默认) | 写 | `module/playlist_update_playcount.js` |
| `/playlist/video/recent` | weapi | 只读 | `module/playlist_video_recent.js` |

### 评论 comment（15）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/comment` | eapi | 写 | `module/comment.js` |
| `/comment/add` | xeapi | 写 | `module/comment_add.js` |
| `/comment/album` | weapi | 只读 | `module/comment_album.js` |
| `/comment/default/text` | weapi | 只读 | `module/comment_default_text.js` |
| `/comment/delete` | xeapi | 写 | `module/comment_delete.js` |
| `/comment/dj` | weapi | 只读 | `module/comment_dj.js` |
| `/comment/floor` | weapi | 只读 | `module/comment_floor.js` |
| `/comment/hot` | weapi | 只读 | `module/comment_hot.js` |
| `/comment/hotwall/square/info` | weapi | 只读 | `module/comment_hotwall_square_info.js` |
| `/comment/hug/list` | eapi(默认) | 只读 | `module/comment_hug_list.js` |
| `/comment/mv` | weapi | 只读 | `module/comment_mv.js` |
| `/comment/playlist` | weapi | 只读 | `module/comment_playlist.js` |
| `/comment/reply` | xeapi | 写 | `module/comment_reply.js` |
| `/comment/report` | eapi(默认) | 写 | `module/comment_report.js` |
| `/comment/video` | weapi | 只读 | `module/comment_video.js` |

### MV（5）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/mv/all` | eapi(默认) | 只读 | `module/mv_all.js` |
| `/mv/detail/info` | weapi | 只读 | `module/mv_detail_info.js` |
| `/mv/exclusive/rcmd` | eapi(默认) | 只读 | `module/mv_exclusive_rcmd.js` |
| `/mv/first` | eapi(默认) | 只读 | `module/mv_first.js` |
| `/mv/sub` | weapi | 写 | `module/mv_sub.js` |

### 视频 video（9）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/video/category/list` | weapi | 只读 | `module/video_category_list.js` |
| `/video/detail` | weapi | 只读 | `module/video_detail.js` |
| `/video/detail/info` | weapi | 只读 | `module/video_detail_info.js` |
| `/video/group` | weapi | 只读 | `module/video_group.js` |
| `/video/group/list` | weapi | 只读 | `module/video_group_list.js` |
| `/video/sub` | weapi | 写 | `module/video_sub.js` |
| `/video/timeline/all` | weapi | 只读 | `module/video_timeline_all.js` |
| `/video/timeline/recommend` | weapi | 只读 | `module/video_timeline_recommend.js` |
| `/video/url` | weapi | 只读 | `module/video_url.js` |

### 搜索 search（4）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/search/hot/detail/v1` | xeapi | 只读 | `module/search_hot_detail_v1.js` |
| `/search/hot/ids` | xeapi | 只读 | `module/search_hot_ids.js` |
| `/search/match` | eapi(默认) | 只读 | `module/search_match.js` |
| `/search/suggest/pc` | eapi(默认) | 只读 | `module/search_suggest_pc.js` |

### 榜单 top/toplist（6）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/top/album` | weapi | 只读 | `module/top_album.js` |
| `/top/list` | eapi(默认) | 只读 | `module/top_list.js` |
| `/top/mv` | weapi | 只读 | `module/top_mv.js` |
| `/top/song` | weapi | 只读 | `module/top_song.js` |
| `/toplist/detail` | weapi | 只读 | `module/toplist_detail.js` |
| `/toplist/detail/v2` | weapi | 只读 | `module/toplist_detail_v2.js` |

### 推荐/相似/曲风/相关（13）

| 路由 | 加密 | 类型 | 上游模块 |
|---|---|---|---|
| `/personalized/mv` | weapi | 只读 | `module/personalized_mv.js` |
| `/personalized/privatecontent` | weapi | 只读 | `module/personalized_privatecontent.js` |
| `/personalized/privatecontent/list` | weapi | 只读 | `module/personalized_privatecontent_list.js` |
| `/recommend/category/configs` | xeapi | 只读 | `module/recommend_category_configs.js` |
| `/recommend/category/set` | xeapi | 写 | `module/recommend_category_set.js` |
| `/recommend/category/songs` | xeapi | 只读 | `module/recommend_category_songs.js` |
| `/recommend/resource` | weapi | 只读 | `module/recommend_resource.js` |
| `/recommend/songs/dislike` | weapi | 写 | `module/recommend_songs_dislike.js` |
| `/recommend/songs/v1` | xeapi | 只读 | `module/recommend_songs_v1.js` |
| `/related/allvideo` | weapi | 只读 | `module/related_allvideo.js` |
| `/simi/artist` | weapi | 只读 | `module/simi_artist.js` |
| `/simi/user` | weapi | 只读 | `module/simi_user.js` |
| `/style/album` | weapi | 只读 | `module/style_album.js` |

## 后续补齐的 200 个接口

以下清单以 MFC-Creations/NeteaseCloudMusicApi 4.42.1 的 `module/` 为基准，现已全部移植（含 `song_url_match`、`playlist_cover_update`）：

`activate_init_profile`, `ad_get`, `ad_listening_rights`, `ad_listening_rights_gain`, `aidj_content_rcmd`, `api`

`audio_match`, `avatar_upload`, `banner_v3`, `batch`, `broadcast_sub`, `calendar`

`captcha_safe_sent`, `captcha_sent`, `captcha_sent_v1`, `captcha_verify`, `cellphone_existence_check`, `chart_detail`

`chart_song_detail`, `check_music`, `cloud`, `cloud_import`, `cloud_lyric_get`, `cloud_match`

`cloud_upload_complete`, `cloud_upload_token`, `countries_code_list`, `creator_authinfo_get`, `daily_signin`, `decrypt`

`device_kickoff`, `device_list`, `deviceinfo_center_upload`, `digitalAlbum_detail`, `digitalAlbum_ordering`, `digitalAlbum_sales`

`dislike_list`, `djRadio_top`, `dj_banner`, `dj_category_excludehot`, `dj_category_list`, `dj_category_recommend`

`dj_catelist`, `dj_difm_all_style_channel`, `dj_difm_channel_subscribe`, `dj_difm_channel_unsubscribe`, `dj_difm_playing_tracks_list`, `dj_difm_subscribe_channels_get`

`dj_hot`, `dj_paygift`, `dj_personalize_recommend`, `dj_program_toplist_hours`, `dj_radio_hot`, `dj_recommend_type`

`dj_sub`, `dj_subscriber`, `dj_today_perfered`, `dj_toplist`, `dj_toplist_hours`, `dj_toplist_newcomer`

`dj_toplist_pay`, `dj_toplist_popular`, `eapi_decrypt`, `event_del`, `event_forward`, `event_privacy`

`fans_group_detail`, `fans_group_feed_recommend`, `fans_group_user_group_detail`, `fans_group_user_groups`, `fanscenter_basicinfo_age_get`, `fanscenter_basicinfo_gender_get`

`fanscenter_basicinfo_province_get`, `fanscenter_overview_get`, `fanscenter_trend_list`, `get_userids`, `history_recommend_songs`, `history_recommend_songs_detail`

`hug_comment`, `inner_version`, `lbs_city_code`, `listentogether_accept`, `listentogether_end`, `listentogether_heatbeat`

`listentogether_play_command`, `listentogether_room_check`, `listentogether_room_create`, `listentogether_status`, `listentogether_sync_list_command`, `listentogether_sync_playlist_get`

`login`, `login_cellphone`, `login_refresh`, `logout`, `middle_play_do_lottery`, `middle_play_lottery_remain_chance`

`mlog_music_rcmd`, `mlog_to_video`, `mlog_url`, `msg_comments`, `msg_forwards`, `msg_notices`

`msg_private`, `msg_private_history`, `msg_recentcontact`, `musician_cloudbean`, `musician_cloudbean_obtain`, `musician_data_overview`

`musician_play_trend`, `musician_sign`, `musician_tasks`, `musician_tasks_new`, `musician_vip_tasks`, `nickname_check`

`pl_count`, `playlist_cover_update`, `playmode_song_vector`, `radio_fm_personal`, `radio_fm_personal_mode`, `radio_fm_trash`

`radio_like_v1`, `radio_sport_get`, `rebind`, `register_cellphone`, `register_checktoken_android`, `register_checktoken_web`

`register_neapikey`, `related_playlist`, `relay_play_state_submit`, `rep_ugc_activity_collect`, `rep_ugc_activity_get`, `rep_ugc_exam_info_get`

`rep_ugc_exam_question_single_get`, `rep_ugc_exam_result_get`, `rep_ugc_exam_start`, `rep_ugc_exam_submit`, `rep_ugc_user_collect-vip`, `rep_ugc_user_get`

`rep_ugc_user_sign`, `rep_ugc_user_vip`, `sati_resource_list`, `sati_resource_list_more`, `sati_resource_sub`, `sati_resource_sub_list`

`sati_tag_list`, `sati_timescene_resources_get`, `scrobble_v1`, `send_album`, `send_playlist`, `send_song`

`send_text`, `setting`, `share_resource`, `sheet_list`, `sheet_preview`, `sign_happy_info`

`simi_mv`, `song_url_match`, `starpick_comments_summary`, `summary_annual`, `thinktank_audit_resource_detail`, `thinktank_audit_resource_update`

`threshold_detail_get`, `ugc_album_get`, `ugc_artist_get`, `ugc_artist_search`, `ugc_detail`, `ugc_mv_get`

`ugc_song_get`, `ugc_user_devote`, `user_audio`, `user_bindingcellphone`, `user_cloud_del`, `user_event_all`

`user_playlist_create`, `user_replacephone`, `user_social_status_edit`, `user_social_status_support`, `user_update`, `verify_getQr`

`verify_qrcodestatus`, `vip_growthpoint_get`, `vip_growthpoint_getall`, `vip_sign`, `voice_delete`, `voice_detail`

`voice_lyric`, `voice_upload`, `voicelist_list_search`, `voicelist_search`, `voicelist_trans`, `weblog`

`yunbei_expense`, `yunbei_rcmd_song`, `yunbei_rcmd_song_history`, `yunbei_receipt`, `yunbei_sign`, `yunbei_task_finish`

`yunbei_task_finish_v1`, `yunbei_task_recommend_song`

