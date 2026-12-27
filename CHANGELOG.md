# Changelog

本文件记录 `neteasy-backend` 的公开版本变更，并作为 GitHub Release 说明的唯一来源。

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循 [Semantic Versioning](https://semver.org/lang/zh-CN/)。发布新版本前，把 `[Unreleased]` 中的变更整理到对应版本章节；推送 `vX.Y.Z` 标签后，Release 工作流会读取对应章节并自动追加发布文件表。

## [Unreleased]

### 新增

- Release 工作流新增 Windows x64 / ARM64 与 Linux x86_64 / ARM64 便携版构建产物。
- Release 说明自动根据本文件与发布产物生成，附带每个文件的平台说明与 SHA-256 表格。
- 新增 `CHANGELOG.md`。

## [1.0.0] - 2026-12-27

首个 1.0.0 正式版本。

### 新增

- 完整移植 NeteaseCloudMusicApi 4.42.1 的全部 461 个 HTTP 接口。
- 实现 weapi / eapi / xeapi、checkToken、neapi 与解灰逻辑。
- 同时提供独立 HTTP 服务与 Android JNI 动态库（arm64-v8a / armeabi-v7a / x86_64）。
- 真实账号实测覆盖歌单、评论写接口、云盘上传与封面 multipart 上传。
- 重写中文 README，移除英文版本。

### 修复

- 修复 Windows 下 localtime 编译错误。

[Unreleased]: https://github.com/42419/neteasy-backend/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/42419/neteasy-backend/releases/tag/v1.0.0
