# neteasy-backend

[English](README.md) | 简体中文

[neteasy_flutter](https://github.com/42419/neteasy_flutter) 所用接口的 Rust 移植版，上游为
[NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi)（下称 NeteaseCloudMusicApi）。
对外仍然是同一套 HTTP 接口，所以 App 里的 `ApiClient` 无需改动；JNI 入口按 `port = 0` 启动，
由系统分配空闲端口并回传——固定端口只要被别的进程占住（旧版残留、并存的另一个安装包、别的应用），
后端就绑不上，App 直接不可用。用它替换内嵌的 `nodejs-mobile` 后端，不再有 JS 运行时，
也没有模块加载带来的启动开销。

## 目录结构（与 NeteaseCloudMusicApi 一一对应）

| 上游                   | 本项目                    | 职责                                                  |
|------------------------|---------------------------|-------------------------------------------------------|
| `util/crypto.js`       | `src/util/crypto.rs`      | weapi / eapi / xeapi 的请求与响应加解密               |
| `util/request.js`      | `src/util/request.rs`     | 请求管线：cookie、请求头、按加密方式分发              |
| `util/option.js`       | `src/util/option.rs`      | 单次请求的选项                                        |
| `util/config.json`     | `src/util/config.rs`      | 域名、应用常量                                        |
| `util/xeapiKey.js`     | `src/util/xeapi_key.rs`   | xeapi 公钥与会话状态                                  |
| `module/*.js`          | `src/module/*.rs`         | 一个接口一个文件；`song_url_v1` 对应 `/song/url/v1`   |
| `server.js`            | `src/server.rs`           | HTTP 路由、query/cookie 处理、Set-Cookie              |
| `generateConfig.js`    | `src/generate_config.rs`  | 设备 ID、xeapi 公钥与 neapi 配置的启动初始化          |

对照的上游版本：NeteaseCloudMusicApi 4.42.1（`9140952`）。

维护约定：新增或修改接口时，先找到上游对应的文件，保持文件名、函数职责和参数命名一致，
这样上游更新时可以按文件逐个对照移植。

## 约定：以上游为准

> 参照源码为 [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi) 4.42.1，
> CI 通过 `UPSTREAM_REPO` 读取它；原作者的署名和 MIT 声明仍保留在 `LICENSE` 和 `NOTICE` 里。

路由、请求路径、加密方式和参数一律以 NeteaseCloudMusicApi 的源码为准，不按截图或别的文档写（那些只用来决定「要加哪些接口」）。
`scripts/check_upstream_parity.py` 把这条约定变成自动检查：每个已移植的模块在上游必须存在，路由必须符合上游 `getModulesDefinitions`
的规则（包括 `special` 表），用到的每个请求路径和加密方式都必须在上游模块的源码里出现。CI 每次推送都会跑（任务 `parity`），
每周还会对最新的上游再跑一次。有意和上游不同的地方要登记在脚本的 `KNOWN_DIFFERENCES` 里，并写明原因。

## 校验方式

`scripts/gen_vectors.js` 会在注入固定随机数的前提下运行上游的 `util/crypto.js`，
生成 `tests/vectors.json`；`tests/crypto_vectors.rs` 断言 Rust 的输出与之逐字节一致
（覆盖 weapi、eapi、xeapi（含会话密钥路径）、响应解密、签名、公钥解密）。

```bash
cargo test
```

上游更新加密逻辑后，重新生成向量即可发现不一致：

```bash
node scripts/gen_vectors.js <NeteaseCloudMusicApi>/util/crypto.js
cargo test
```

（`crypto.js` 依赖 `crypto-js` 和 `node-forge`，并会 `require('./zstd')`，
在临时目录里安装这两个包、把 `zstd` 桩成空模块即可。）

## 移植状态

App 实际调用的接口（取自 `ApiClient` 的用法），以及上游使用的加密方式：

| 路由 | 加密方式 | 状态 |
|------|----------|------|
| `/login/qr/key`、`/login/qr/create`、`/login/qr/check`、`/login/status` | eapi / 本地生成 / eapi / weapi | 已移植，国内网络实测通过 |
| `/song/url/v1` | xeapi | 已移植，国内网络实测通过 |
| `/song/detail`、`/lyric`、`/lyric/new` | weapi / eapi | 已移植，国内网络实测通过 |
| `/search`、`/search/suggest`、`/search/hot` | eapi / weapi / eapi | 已移植，国内网络实测通过 |
| `/playlist/detail`、`/playlist/track/all`、`/user/playlist`、`/user/detail` | eapi / weapi | 已移植，国内网络实测通过 |
| `/recommend/songs`、`/personalized`、`/toplist`、`/banner`、`/album` | weapi / eapi | 已移植，国内网络实测通过 |
| `/likelist`、`/like` | eapi / weapi | 已移植，国内网络实测通过 |
| `/comment/new`、`/comment/like` | eapi / weapi | 已移植，国内网络实测通过 |
| `/comment/add` | xeapi + checkToken v3 | 已移植（反作弊 token 已实现，未联网验证） |

首页用到的接口（给 Flutter 版用）：`homepage/block/page`、`homepage/dragon/ball`、`program/recommend`、
`personalized/newsong`、`personalized/djprogram`、标签歌单、`style/*`、`dj/*`、`top/artists`、`toplist/artist`、
`voicelist/*` 已移植；请求的路径、加密方式和参数由测试解密核对，返回结构用游客身份联网检查过。
详见 [docs/home-api.md](docs/home-api.md)。

「我的」页用到的接口（个人信息、会员、最近播放、网盘、云贝、听歌数据、收藏等，共 62 个只读路由）：已移植，请求由测试核对，
并用游客身份联网检查、和上游在同一台机器上对比过。会改动账号状态的接口（签到、领取、关注、改资料、新建/导入歌单等）已在后续 200 个接口批次中按上游源码一并补齐。
详见 [docs/profile-api.md](docs/profile-api.md)。

播放和搜索用到的接口：`scrobble`（听歌打点，和上游一样分 startplay + play 两步上报）和搜索一套（`cloudsearch`、
`search/default`、`search/hot/detail`、`search/multimatch`、`search/suggest/mobile`、`search/song/list/page`、`search/lyric`）：已移植，请求由测试核对，返回结构并与上游的对比用游客身份联网检查过。
详见 [docs/search-scrobble-api.md](docs/search-scrobble-api.md)。

「关注」页用到的接口（`event` 动态流、`user/event`、`user/follow/mixed`、`comment/event`、`event/search`、热门话题），
以及这个页面自己的两个操作 `follow`（关注 / 取关）和 `resource/like`（点赞）：已移植，请求由测试核对，动态条目的结构用公开用户联网检查过。
动态的转发、删除、改隐私和分享（`event_forward`、`event_del`、`event_privacy`、`share_resource`）也已在后续 200 个接口批次中补齐。详见 [docs/follow-api.md](docs/follow-api.md)。

播放页相关的接口（`song/red/count`、`song/chorus`、`song/creators`、`playlist/tracks`、`song/wiki/summary`、`music/first/listen/info`、
`simi/song`、`simi/playlist`、`comment/music`、`artist/detail`、`artist/sub`、`mv/detail`、`mv/url`、`song/download/url/v1`、`comment/info/list`）：
逐个模块取自参照源码；请求由测试核对，读接口用游客身份联网检查过并和 Node 版对比。`playlist/tracks` 和 `artist/sub` 是写操作。
详见 [docs/playback-api.md](docs/playback-api.md)。

核心内容接口（常用优先批次，共 116 个）：歌曲、专辑、歌手、歌单、评论、MV、视频、搜索、榜单、推荐/相似/曲风/相关等常用接口已移植，
取自 NeteaseCloudMusicApi 的延续仓库 MFC-Creations/NeteaseCloudMusicApi 4.42.1；请求由测试核对，只读接口已用游客身份联网抽检（部分需要登录的接口返回 301）。
详见 [docs/content-api.md](docs/content-api.md)。

其余 200 个接口（含登录、云盘、消息、主播/音乐人、播客、一起听、上传、NCBL `scrobble/v1`、反作弊 checkToken、neapi、解灰等）已按 MFC-Creations/NeteaseCloudMusicApi 4.42.1 全部移植，目前在 `docs/content-api.md` 的清单里可查看。
`/register/anonimous`、`/register/xeapikey` 仍作为普通接口保留；启动只初始化设备 ID、xeapi 公钥与 neapi 配置。

## 与上游的差异

- **启动**：先绑定端口，设备 ID、xeapi 公钥和 neapi 配置在后台初始化（与上游 `generateConfig.js` 一致，不自动注册游客 token）。
  设备 ID 和 xeapi 公钥缓存在 `--data-dir`，下次启动直接复用，热启动即刻可用（首次冷启动期间的请求会等待初始化，最长 20 秒）。
- GET 响应缓存（2 分钟，对应上游的 apicache）做得更保守：只缓存白名单里读多写少的路由，缓存键包含全部参数和登录身份（`MUSIC_U`），
  带 `Set-Cookie` 或业务码不是 200 的响应一律不缓存。`--cache-ttl <秒>` 调整、`--no-cache` 关闭。没有 CORS 中间件、没有静态页面
  （只在本机回环地址给 App 用）。
- 仍未移植：PAC 代理（`query.proxy` 包含 `pac` 的情况）。标准 HTTP(S) 代理（`query.proxy`）、`linuxapi` 加密、`neapi`、`checkToken`（web/android 反作弊）、`unblock` 解灰和随机国内 IP 已按上游实现。
- `/login/qr/check` 在上游失败时表现为 404（上游 catch 里引用了作用域外变量，会抛 ReferenceError）。

## 风控与随机中国 IP

- `randomCNIP=true`（query 参数）或 `--random-cn-ip`（服务器默认，对应上游环境变量 `ENABLE_RANDOM_CN_IP`）会把
  `X-Real-IP` / `X-Forwarded-For` 填成 `data/china_ip_ranges.txt`（取自 NeteaseCloudMusicApi）里的随机 IP。和上游的 `global.cnIp`
  一样，每次运行只生成一个并一直复用；`randomCNIP=false` 可对单次请求关闭；客户端地址是 `::1` 时同样会用它。国内网络不需要。
- 与上游一致，包括 `-460` 在内的响应都原样透传：不会自动重试，也不会额外添加 `neteasyHint` 字段；
  `randomCNIP` 只影响上面的请求头填充。

## 生命周期（Android / 嵌入使用）

`spawn_server(opts)` 在独立线程里运行服务，端口绑定成功后才返回；`ServerHandle::stop()` 停止服务并等待线程退出。
JNI：`RustBackend.start(dataDir, port)`、`RustBackend.stop()`、`RustBackend.isRunning()`。

## CI

- `ci.yml`：fmt、clippy（`-D warnings`）、测试；另有 `android` 任务，交叉编译 `arm64-v8a` 的 `cdylib` 并报告体积。
- `upstream-check.yml`（每周）：用最新上游 `crypto.js` 重新生成对拍向量并跑加密测试，上游改了加密就会失败。
- `smoke.yml`（手动）：对真实网易云服务器跑一遍各接口，结果以 annotation 形式输出。

在同一台 runner 上与上游 NeteaseCloudMusicApi 做的联网 A/B 对照（`compare.yml`）：游客注册、`/song/url/v1`、
`/playlist/track/all`、`/login/status`、`/song/detail` 结果一致，单次调用延迟 0~2 秒。

本地运行：`cargo run -- --port 19800 --data-dir ./data`（`--port 0` 由系统分配空闲端口，
实际端口见启动日志）。

## 许可

MIT。加密常量和请求逻辑派生自 NeteaseCloudMusicApi（MIT），详见 `LICENSE` 与 `NOTICE`。
