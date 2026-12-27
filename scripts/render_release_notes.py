#!/usr/bin/env python3
"""从 CHANGELOG.md 和发布产物生成 GitHub Release 正文。

正文由两部分组成：
1. CHANGELOG.md 中对应版本章节的完整内容；
2. 发布文件表（空表头、target、SHA-256），文件链接指向本 Tag 的 Release 下载地址。

脚本只依赖 Python 标准库，发布工作流和本地预演都可以直接运行。
"""

from __future__ import annotations

import argparse
import hashlib
import re
import sys
import urllib.parse
from pathlib import Path

# 顺序即 Release 说明表格中的展示顺序；新增或改名发布文件时需同步更新这里。
ASSET_DESCRIPTIONS: tuple[tuple[str, str], ...] = (
    (
        "neteasy-backend-x86_64-pc-windows-msvc.zip",
        "Windows x64 便携版（解压后运行 `neteasy-backend.exe`）",
    ),
    (
        "neteasy-backend-aarch64-pc-windows-msvc.zip",
        "Windows ARM64 便携版（解压后运行 `neteasy-backend.exe`）",
    ),
    (
        "neteasy-backend-x86_64-unknown-linux-gnu.tar.gz",
        "Linux x86_64 便携版（glibc，解压后运行 `./neteasy-backend`）",
    ),
    (
        "neteasy-backend-aarch64-unknown-linux-gnu.tar.gz",
        "Linux ARM64 便携版（glibc，解压后运行 `./neteasy-backend`）",
    ),
    (
        "libneteasy_backend-arm64-v8a.so",
        "Android arm64-v8a JNI 动态库",
    ),
    (
        "libneteasy_backend-armeabi-v7a.so",
        "Android armeabi-v7a JNI 动态库",
    ),
    (
        "libneteasy_backend-x86_64.so",
        "Android x86_64 JNI 动态库",
    ),
    (
        "SHA256SUMS",
        "以上全部发布文件的校验清单（不含本文件自身）",
    ),
)


def normalize_version(tag: str) -> str:
    """把 v1.2.3 或 1.2.3 统一成 1.2.3。"""
    return tag[1:] if tag.startswith("v") else tag


def extract_changelog_section(changelog: str, version: str) -> str:
    """提取 `## [version]` 标题到下一个 `## ` 标题之间的内容。"""
    heading = re.compile(
        rf"^##\s+\[{re.escape(version)}\](?:\s+-\s+\d{{4}}-\d{{2}}-\d{{2}})?\s*$",
        re.MULTILINE,
    )
    match = heading.search(changelog)
    if not match:
        raise ValueError(
            f"CHANGELOG.md 中找不到版本 {version} 的章节"
            f"（应使用 `## [{version}] - YYYY-MM-DD` 标题）"
        )

    body_start = match.end()
    next_heading = re.search(r"^##\s+", changelog[body_start:], re.MULTILINE)
    body = changelog[body_start : body_start + next_heading.start()] if next_heading else changelog[body_start:]
    body_lines = body.splitlines()
    # Keep a Changelog 的链接定义（如 `[1.0.0]: https://...`）不属于版本正文，剔除尾部这些行。
    while body_lines:
        stripped = body_lines[-1].strip()
        if not stripped or re.fullmatch(r"\[[^\]]+\]:\s+\S+", stripped):
            body_lines.pop()
        else:
            break
    body = "\n".join(body_lines).strip()
    if not body:
        raise ValueError(f"CHANGELOG.md 中版本 {version} 的章节内容为空")
    return body


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def render_release_notes(tag: str, repo: str, changelog_text: str, dist_dir: Path) -> str:
    version = normalize_version(tag)
    changelog_section = extract_changelog_section(changelog_text, version)

    expected_names = [name for name, _ in ASSET_DESCRIPTIONS]
    actual_names = sorted(path.name for path in dist_dir.iterdir() if path.is_file())
    missing = [name for name in expected_names if name not in actual_names]
    unexpected = [name for name in actual_names if name not in expected_names]
    if missing or unexpected:
        details = []
        if missing:
            details.append("缺少: " + ", ".join(missing))
        if unexpected:
            details.append("未登记说明: " + ", ".join(unexpected))
        raise ValueError("发布目录内容与 Release 说明配置不一致（" + "；".join(details) + "）")

    lines = [
        f"# Release {tag}",
        "",
        "## 更新内容",
        "",
        changelog_section,
        "",
        "## 发布文件",
        "",
        "| | target | SHA-256 |",
        "| --- | --- | --- |",
    ]

    for name, description in ASSET_DESCRIPTIONS:
        digest = sha256_file(dist_dir / name)
        download_url = (
            f"https://github.com/{repo}/releases/download/"
            f"{urllib.parse.quote(tag)}/{urllib.parse.quote(name)}"
        )
        lines.append(f"| [{name}]({download_url}) | {description} | `{digest}` |")

    lines.extend(
        [
            "",
            "Linux / macOS 可在下载目录执行 `sha256sum -c SHA256SUMS` 校验文件；"
            "Windows 可用 `certutil -hashfile <文件名> SHA256` 对照上表或 `SHA256SUMS`。",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", required=True, help="Release 标签，例如 v1.0.0")
    parser.add_argument("--repo", default="42419/neteasy-backend", help="GitHub 仓库，格式 owner/repo")
    parser.add_argument("--changelog", default="CHANGELOG.md", type=Path, help="CHANGELOG 文件路径")
    parser.add_argument("--dist", required=True, type=Path, help="包含全部发布文件的目录")
    parser.add_argument("--output", type=Path, help="输出文件路径；省略则写到标准输出")
    args = parser.parse_args()

    try:
        notes = render_release_notes(
            tag=args.tag,
            repo=args.repo,
            changelog_text=args.changelog.read_text(encoding="utf-8"),
            dist_dir=args.dist,
        )
    except (OSError, ValueError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1

    if args.output:
        args.output.write_text(notes, encoding="utf-8")
    else:
        sys.stdout.write(notes)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
