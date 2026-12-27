# neteasy-backend

<p align="center">
  <a href="https://github.com/42419/neteasy-backend/releases">
    <img src="https://img.shields.io/github/v/release/42419/neteasy-backend?style=flat-square" alt="GitHub Release" />
  </a>
  <a href="https://github.com/42419/neteasy-backend/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/42419/neteasy-backend/ci.yml?branch=main&style=flat-square" alt="CI" />
  </a>
  <a href="https://github.com/42419/neteasy-backend/blob/main/LICENSE">
    <img src="https://img.shields.io/github/license/42419/neteasy-backend?style=flat-square" alt="License" />
  </a>
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/Rust-stable-orange?style=flat-square&logo=rust" alt="Rust" />
  </a>
</p>

## 项目简介

网易云音乐第三方 API 的 Rust 实现，从 [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi) 4.42.1 移植了全部 **461 个** HTTP 接口。路由、请求路径、参数、加密方式（weapi / eapi / xeapi）与返回结构均以上游源码为准，可直接作为独立 HTTP 服务运行，也可编译为 Android 动态库嵌入应用。

项目以 MIT License 开源，详见 [LICENSE](./LICENSE)。

> [!IMPORTANT]
>
> - 本项目是自由项目，不带任何担保，在 MIT License 许可下可自由使用、修改和分发。
> - 本项目与网易云音乐官方没有关联，接口定义与加密逻辑来自社区维护的上游项目。
> - 请遵守网易云音乐服务条款，控制请求频率，不要用于批量或高频访问；因使用本项目产生的账号或数据风险由使用者自行承担。
> - 原作者的署名与 MIT 声明保留在 [LICENSE](./LICENSE) 和 [NOTICE](./NOTICE) 中。

## 主要特性

- **完整接口移植**：覆盖登录、用户、歌曲、专辑、歌手、歌单、评论、MV、视频、搜索、榜单、推荐、云盘、消息、播客 / DJ、一起听、上传、解灰等 461 个 HTTP 接口。
- **加密与请求管线**：实现 weapi、eapi、xeapi 请求与响应加解密、签名、checkToken 反作弊、neapi 与解灰逻辑。
- **上游一致性检查**：每个移植模块必须在上游存在，路由、请求路径和加密方式由 `scripts/check_upstream_parity.py` 自动核对，CI 每次推送都会运行。
- **独立服务与 Android 嵌入**：同一套代码既可编译为可执行文件，也可编译为 `cdylib` 供 Android 通过 JNI 启动。
- **可控的缓存与风控**：只缓存白名单内的只读 GET 路由，支持关闭缓存；可选随机国内 IP 请求头，响应（包括 `-460`）原样透传，不做自动重试。

## 快速开始

### 环境要求

- Rust stable 与 Cargo
- 仅在重新生成加密对拍向量时需要 Node.js

### 使用预编译产物

每次发布会在 [Releases](https://github.com/42419/neteasy-backend/releases) 页面附带以下便携包，以及 Android 动态库和 `SHA256SUMS`：

| 文件 | 目标 | 使用方式 |
| --- | --- | --- |
| `neteasy-backend-x86_64-pc-windows-msvc.zip` | Windows x64 便携版 | 解压后运行 `neteasy-backend.exe` |
| `neteasy-backend-aarch64-pc-windows-msvc.zip` | Windows ARM64 便携版 | 解压后运行 `neteasy-backend.exe` |
| `neteasy-backend-x86_64-unknown-linux-gnu.tar.gz` | Linux x86_64 便携版（glibc） | 解压后运行 `./neteasy-backend` |
| `neteasy-backend-aarch64-unknown-linux-gnu.tar.gz` | Linux ARM64 便携版（glibc） | 解压后运行 `./neteasy-backend` |
| `libneteasy_backend-<abi>.so` | Android JNI 动态库 | 见 [docs/android-integration.md](docs/android-integration.md) |

Release 正文由 [CHANGELOG.md](./CHANGELOG.md) 与构建产物自动生成，会列出每个文件的平台说明和 SHA-256。

### 编译并启动

```bash
cargo build --release --bin neteasy-backend

# Linux / macOS
./target/release/neteasy-backend --port 19800 --data-dir ./data

# Windows
.\target\release\neteasy-backend.exe --port 19800 --data-dir .\data
```

默认监听 `127.0.0.1:19800`。启动后即可通过同一套 HTTP 接口访问：

```bash
curl -G "http://127.0.0.1:19800/search" --data-urlencode "keywords=晴天"
```

需要登录的接口，把登录接口返回的 cookie 通过 query / body 的 `cookie` 参数或 `Cookie` 请求头传入即可。

### 命令行参数

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `--host <host>` | `127.0.0.1` | 监听地址，默认只监听本机回环地址 |
| `--port <port>` | `19800` | 监听端口；传 `0` 由系统分配空闲端口并在启动日志中打印 |
| `--data-dir <dir>` | `./data` | 设备 ID、xeapi 公钥、neapi 配置缓存目录 |
| `--cache-ttl <secs>` | `120` | GET 响应缓存时长（秒），`0` 表示关闭 |
| `--no-cache` | 关闭 | 禁用 GET 响应缓存 |
| `--random-cn-ip` | 关闭 | 用随机国内 IP 填充 `X-Real-IP` / `X-Forwarded-For` |
| `--list-routes` | - | 打印所有已注册路由后退出 |
| `-h`, `--help` | - | 查看帮助 |

## 配合 neteasy_flutter 使用

本项目已被 [neteasy_flutter](https://github.com/42419/neteasy_flutter) 用作嵌入式后端，替换其早期内嵌的 `nodejs-mobile`。Android 侧不再需要打包 Node.js 运行时或复制 JS 资源，构建产物是 `libneteasy_backend.so`（`arm64-v8a`、`armeabi-v7a`、`x86_64` 三个 ABI），通过固定的 JNI 类 `top.yunov.neteasy.RustBackend` 启动：

```kotlin
val port = RustBackend.start(File(filesDir, "neteasy-backend").absolutePath, 0)
val baseUrl = "http://127.0.0.1:$port"
```

`port` 传 `0` 表示由系统分配空闲端口，`start` 返回实际监听的端口；`stop()` 停止服务，`port()` 查询当前端口，`isRunning()` 查询运行状态。App 的业务代码继续使用原有 HTTP 接口，只需把返回的端口交给请求层。完整的 ABI 文件放置、Kotlin 桥接和 R8 注意事项见 [docs/android-integration.md](docs/android-integration.md)。

Release 页面除桌面便携包外，直接附带 Android 的三个 `.so` 文件和 `SHA256SUMS`，也可以本地交叉编译：

```bash
cargo install cargo-ndk
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o jniLibs build --release --lib
```

## 移植范围与文档

对照的上游版本：NeteaseCloudMusicApi 4.42.1（`9140952`）。模块按上游文件名一一对应，例如上游 `module/song_url_v1.js` 对应 `src/module/song_url_v1.rs` 和路由 `/song/url/v1`。

| 文档 | 内容 |
| --- | --- |
| [docs/content-api.md](docs/content-api.md) | 全部 461 个接口清单、验证记录与已知限制 |
| [docs/home-api.md](docs/home-api.md) | 首页接口 |
| [docs/profile-api.md](docs/profile-api.md) | 个人信息、会员、云盘、收藏等个人页接口 |
| [docs/search-scrobble-api.md](docs/search-scrobble-api.md) | 搜索与听歌记录接口 |
| [docs/follow-api.md](docs/follow-api.md) | 关注与动态接口 |
| [docs/playback-api.md](docs/playback-api.md) | 播放页相关接口 |
| [docs/android-integration.md](docs/android-integration.md) | Android / JNI 集成说明 |

### 目录结构

| 上游 | 本项目 | 职责 |
| --- | --- | --- |
| `util/crypto.js` | `src/util/crypto.rs` | weapi / eapi / xeapi 请求与响应加解密 |
| `util/request.js` | `src/util/request.rs` | 请求管线：cookie、请求头、按加密方式分发 |
| `util/option.js` | `src/util/option.rs` | 单次请求的选项 |
| `util/config.json` | `src/util/config.rs` | 域名与应用常量 |
| `util/xeapiKey.js` | `src/util/xeapi_key.rs` | xeapi 公钥与会话状态 |
| `module/*.js` | `src/module/*.rs` | 一个接口一个文件 |
| `server.js` | `src/server.rs` | HTTP 路由、query / cookie 处理、Set-Cookie |
| `generateConfig.js` | `src/generate_config.rs` | 设备 ID、xeapi 公钥与 neapi 配置初始化 |

## 约定与校验

> 参照源码为 [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi) 4.42.1（`9140952dd469dbd3a8d1979fc3ea03bb3582eb9c`）。

路由、请求路径、加密方式和参数一律以上游源码为准，不按截图或第三方文档编写。`scripts/check_upstream_parity.py` 会把这条约定变成自动检查：每个已移植模块在上游必须存在，路由必须符合上游 `getModulesDefinitions` 的规则（包括 `special` 表），用到的每个请求路径和加密方式都必须出现在上游模块源码中。有意与上游不同的地方登记在脚本的 `KNOWN_DIFFERENCES` 中并写明原因。

本地检查：

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --bin neteasy-backend
python3 scripts/check_upstream_parity.py <NeteaseCloudMusicApi 目录> target/debug/neteasy-backend
```

加密对拍：`scripts/gen_vectors.js` 在注入固定随机数的前提下运行上游 `util/crypto.js`，生成 `tests/vectors.json`；`tests/crypto_vectors.rs` 断言 Rust 输出与之逐字节一致（weapi、eapi、xeapi 含会话密钥路径、响应解密、签名、公钥解密）。上游更新加密逻辑后可重新生成：

```bash
node scripts/gen_vectors.js <NeteaseCloudMusicApi>/util/crypto.js
cargo test
```

CI 工作流：

- `ci.yml`：fmt、clippy、测试；`parity` 上游一致性检查；`android` 交叉编译三个 ABI 的 `cdylib` 并检查导出符号与体积。
- `upstream-check.yml`（每周）：用最新上游 `crypto.js` 重新生成向量并运行加密测试。
- `compare.yml`：在同一 runner 上与上游 NeteaseCloudMusicApi 做联网 A/B 对照。
- `smoke.yml`（手动）：对真实网易云服务器运行接口抽检并以 annotation 输出结果。
- `release.yml`：推送 `v*` 标签或手动触发后构建 Android 三个 `.so`、Windows x64 / ARM64 与 Linux x86_64 / ARM64 便携包，生成 `SHA256SUMS`，并从 `CHANGELOG.md` 提取版本说明、生成发布文件表后上传到 GitHub Release。

## 与上游的差异与注意事项

- **启动流程**：先绑定端口，再在后台初始化设备 ID、xeapi 公钥和 neapi 配置（对应上游 `generateConfig.js`，不自动注册匿名 token）。初始化结果缓存在 `--data-dir` 中，下次启动直接复用；冷启动期间的请求会等待初始化，最长 20 秒。
- **GET 响应缓存**：比上游的 apicache 更保守，只缓存白名单内读多写少的路由；缓存键包含全部参数和登录身份（`MUSIC_U`），带 `Set-Cookie` 或业务码不是 200 的响应不缓存。没有 CORS 中间件和静态页面，服务默认只面向本机回环地址。
- **未移植功能**：PAC 代理（`query.proxy` 包含 `pac`）尚未移植；标准 HTTP(S) 代理、`linuxapi` 加密、`neapi`、web / android `checkToken`、`unblock` 解灰与随机国内 IP 已按上游实现。
- **错误行为**：`/login/qr/check` 在上游失败时表现为 404（上游 catch 块抛 ReferenceError）；413 和畸形 JSON 请求体返回 Express 默认风格错误页，但不包含 Node 运行时堆栈，文案与上游不完全一致。
- **旧版歌单操作**：`/playlist/track/add`、`/playlist/track/delete` 在上游和本项目都会返回 `401 无权限操作歌单`，应改用 `/playlist/tracks?op=add|del&pid=...&tracks=...`。

## 风控与随机国内 IP

- `randomCNIP=true`（query 参数）或 `--random-cn-ip`（服务端默认，对应上游环境变量 `ENABLE_RANDOM_CN_IP`）会把 `X-Real-IP` / `X-Forwarded-For` 填成 `data/china_ip_ranges.txt`（取自 NeteaseCloudMusicApi）中的随机 IP。与上游的 `global.cnIp` 一样，每次运行只生成一个并持续复用；`randomCNIP=false` 可对单次请求关闭，客户端地址为 `::1` 时同样使用该逻辑。国内网络通常不需要开启。
- 与上游一致，包括 `-460` 在内的响应都原样透传，不会自动重试，也不会额外添加 `neteasyHint` 字段。

## 更新日志与发布

版本变更记录在 [CHANGELOG.md](./CHANGELOG.md)。准备发布时，在 `CHANGELOG.md` 中把对应版本整理为 `## [x.y.z] - YYYY-MM-DD` 章节，然后在 `main` 对应提交打 `vX.Y.Z` 标签并推送。`release.yml` 会构建 Windows x64 / ARM64 便携包、Linux x86_64 / ARM64 便携包和 Android 三个 ABI 的 `.so`，生成 `SHA256SUMS`，并读取该版本章节自动生成包含文件说明与 SHA-256 的 Release 说明。

## 许可证与致谢

本项目以 [MIT License](./LICENSE) 发布。加密常量、请求管线和接口定义派生自 [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi)（MIT），其延续自 `api-enhanced` 与原作者 Binaryify 的项目；`data/china_ip_ranges.txt` 同样取自该上游。

感谢上游项目及所有参与逆向、维护和贡献接口的开发者。本项目与网易云音乐官方没有关联。
