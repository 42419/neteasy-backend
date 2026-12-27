# 播放页、歌曲百科、MV 与下载接口（给 neteasy_flutter 用）

这一批接口的**路径、加密方式、参数和默认值都逐行取自参照源码 [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi) 里的同名模块**，
而不是照参考文档写；CI 里的「对照上游」任务会检查这一点。参考文档只用来决定「要加哪些接口」。

验证程度：返回结构来自 GitHub Actions（境外、游客身份）对真实服务器的调用，并和 Node 版在同一台机器上对比过；
请求参数由单元测试解密核对。需要登录的、写操作的会明确标出。

## 1. 第一批：播放页主页、歌词、队列

| 路由 | 参数 | 说明 | 验证 |
|---|---|---|---|
| `GET /song/red/count` | `id` | 歌曲红心数：`data.count`、`data.countDesc` | 联网通 |
| `GET /song/chorus` | `id` | 副歌 / 高潮片段位置（进度条上的标记）：返回 `chorus`、`data` | 联网通 |
| `GET /song/creators` | `id` | 创作者（作曲、作词等）：返回 `data`、`message` | 联网通 |
| `GET /playlist/tracks` | `op`（`add` 或 `del`）、`pid`（歌单 id）、`tracks`（逗号分隔的歌曲 id） | **写操作**：往歌单里加 / 删歌曲，见下 | 只核对了请求（需要登录） |

### `/playlist/tracks` 的返回结构（和上游一致，有两处和直觉不同）

1. **成功时 `body` 是一个嵌套结构**：`{ "status": 200, "body": <网易云的返回>, "cookie": [...] }`（上游写的是 `body: { ...res }`）。
   所以要取网易云的 `code` 得用 `body.body.code`，不是 `body.code`。
2. **歌曲已经在歌单里**（网易云返回 `512`）时，后端会把每个 id 重复一遍再请求一次，这次的结果**不再套那层嵌套**，直接是网易云的返回。
3. 其他错误：HTTP 状态码是 200，`body` 就是错误内容（比如 `{ "code": 404, "message": "..." }`），要看 `body.code` 判断；
   没传 `tracks` 参数时和上游一样表现为 404 `Not Found`。

## 2. 第二批：歌曲百科页

| 路由 | 参数 | 说明 | 验证 |
|---|---|---|---|
| `GET /song/wiki/summary` | `id` | 歌曲百科摘要：`data` 里有 `blocks`、`cursor`、`hasMore`、`pageCodeContext`、`pageConfig` | 联网通 |
| `GET /music/first/listen/info` | `id` | 你第一次听这首歌的信息 | 游客返回 `301`，需要登录 |
| `GET /simi/song` | `id`、`limit`（默认 50）、`offset`（默认 0） | 相似歌曲：`songs[]`。**这个接口返回旧格式字段**（`album`、`artists`），不是 `al` / `ar` | 联网通 |
| `GET /simi/playlist` | 同上 | 包含这首歌的相似歌单：`playlists[]` | 联网通 |
| `GET /comment/music` | `id`、`limit`（默认 20）、`offset`（默认 0）、`before`（上一页最后一条评论的时间，默认 0） | 歌曲评论：`total`、`more`、`hotComments[]`、`comments[]` | 联网通 |
| `GET /artist/detail` | `id` | 艺人头部信息：`data` 里有 `artist`、`videoCount`、`blacklist`、`showPriMsg`、`preferShow` 等 | 联网通 |
| `GET /artist/sub` | `id`、`t` | **写操作**：`t=1` 收藏艺人，其他值（或不传）取消收藏 | 只核对了请求（需要登录） |

## 3. 第三批：MV 和下载

| 路由 | 参数 | 说明 | 验证 |
|---|---|---|---|
| `GET /mv/detail` | **`mvid`**（注意不是 `id`） | MV 详情：`data` 里有 `artistId`、`artistName`、`artists`、`briefDesc`、`brs`、`commentCount`、`commentThreadId`、`cover` 等 | 联网通 |
| `GET /mv/url` | `id`、`r`（清晰度，默认 1080） | MV 播放地址：`data` 里有 `id`、`fee`、`mvFee`、`expi`、`md5`、`code`、`msg`、`promotionVo` 等；播放地址字段我没看到（输出只取了字母序的前 8 个字段） | 联网通 |
| `GET /song/download/url/v1` | `id`、`level` | 歌曲下载地址，结构和 `song/url/v1` 相近（`data` 里有 `br`、`canExtend`、`channelLayout` 等） | 游客身份联网通 |
| `GET /comment/info/list` | `ids`（或 `id`，逗号分隔）、`type`（默认 0 歌曲） | 批量查评论数，见下 | 联网通 |

- `level` 取值：`standard`、`exhigh`、`lossless`、`hires`、`jyeffect`、`vivid`、`jymaster`、`sky`（上游不校验取值）。
  `level=vivid` 时后端会把请求身份换成 `os=android`、`appver=9.5.61`，这是上游的做法。
- `comment/info/list` 返回 `data[]`，**每个资源一项**，字段有 `commentCount`、`commentCountDesc`（形如「1w+」）、`likedCount`、`liked`、`comments`、
  `latestLikedUsers`、`musicianSaidCount` 等。播放页只想要评论总数的话，用 `commentCount` 或 `commentCountDesc` 就够了，不必拉整页评论。
  `type`：`0` 歌曲、`1` MV、`2` 歌单、`3` 专辑、`4` 播客节目、`5` 视频、`6` 动态；后端用 `util/config.rs` 里和上游一致的类型表推出资源类型编号，不认识的类型不会带这个字段。

## 4. 缓存

会缓存 2 分钟（按参数区分）：`song/red/count`、`song/chorus`、`song/creators`、`song/wiki/summary`、`simi/song`、`simi/playlist`、`mv/detail`。

**不缓存**：
- `artist/detail`：含「是否已关注」，收藏艺人之后要立刻变化；
- `comment/music`：评论的点赞状态；
- `mv/url`、`song/download/url/v1`：地址会过期；
- `music/first/listen/info`：个人数据；
- `playlist/tracks`、`artist/sub`：写操作。

需要强制刷新时带上 `timestamp=<毫秒>`。

## 5. 还没有验证的

- `playlist/tracks`、`artist/sub` 在真实服务器上的行为（需要登录账号），目前只有请求层的单元测试，以及用假服务器模拟的 `512` 重试、错误透传和嵌套返回结构；
- `music/first/listen/info` 登录后的返回结构；
- `mv/url` 里的播放地址字段名。
