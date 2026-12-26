#!/usr/bin/env python3
"""对照上游 NeteaseCloudMusicApi，检查本项目的路由、请求路径和加密方式没有偏离。

约定：以 NeteaseCloudMusicApi 的源码为准，截图或别的文档只用来决定「要加哪些接口」，不能决定路径和参数。
本脚本把这条约定变成自动检查，对每个已移植的模块：

1. 上游必须有同名模块（module/<标识符>.js）；
2. 路由必须符合上游 `getModulesDefinitions` 的规则（文件名里的 `_` 换成 `/`，`server.js` 里 `special` 表里的模块除外）；
3. 本项目用到的每个请求路径（`/api/...`）都必须在上游同名模块的源码里出现；
4. 本项目用到的每种加密方式都必须在上游同名模块里出现过。

只检查「本项目有没有凭空写出上游没有的东西」；上游里本项目没移植的分支（比如 unblock）不算偏离。

用法：check_upstream_parity.py <NeteaseCloudMusicApi 目录> <neteasy-backend 可执行文件>
"""
import pathlib
import re
import subprocess
import sys

# 有意和上游不同的模块：模块标识符 -> 原因。新增条目必须写明原因，评审时要看。
KNOWN_DIFFERENCES = {
    # 上游这个模块直接用 axios 请求，不走 createOption，所以拿不到加密方式
    "register_xeapikey": "上游直接用 axios 请求，没有 createOption",
}

# 文件名和路由标识符不同的模块（上游唯一一个带连字符的文件名）。
UPSTREAM_FILE_ALIASES = {
    "rep_ugc_user_collect_vip": "rep_ugc_user_collect-vip",
}


def strip_comments(text: str, line_prefixes) -> str:
    return "\n".join(l for l in text.splitlines() if not l.strip().startswith(line_prefixes))


def norm(uri: str, pattern: str) -> str:
    return re.sub(pattern, "{}", uri)


def upstream_info(path: pathlib.Path):
    text = strip_comments(path.read_text(encoding="utf-8"), ("//", "*", "/*"))
    # 同时纳入本模块 require 的同目录辅助模块（例如 user_event_all -> user_event）。
    texts = [text]
    for req in re.findall(r"""require\(\s*['"]\./([^'"]+\.js)['"]\s*\)""", text):
        helper = path.parent / req
        if helper.exists():
            texts.append(strip_comments(helper.read_text(encoding="utf-8"), ("//", "*", "/*")))
    combined = "\n".join(texts)
    uris = {
        norm(u.strip(), r"\$\{[^}]*\}")
        for u in re.findall(r"""[`'"]((?:/api/)[^`'"]*?)[`'"]""", combined)
    }
    # 上游有时用字符串拼接生成路径（'/api/x/' + type）：以 / 结尾的路径后面带动态部分
    uris |= {u + "{}" for u in uris if u.endswith("/")}
    cryptos = set()
    for m in re.finditer(r"createOption\(\s*query\s*(?:,\s*['\"]([a-z]*)['\"])?", text):
        cryptos.add(m.group(1) or "")
    return uris, cryptos


def ours_info(path: pathlib.Path):
    text = strip_comments(path.read_text(encoding="utf-8"), ("//",))
    uris = {
        norm(u, r"\{[^}]*\}")
        for u in (m.strip() for m in re.findall(r'"(/api/[^"]*)"', text))
        if " " not in u
    }
    cryptos = {m.group(1) for m in re.finditer(r'create_option(?:_with)?\(\s*&query\s*,\s*"([a-z]*)"', text)}
    return uris, cryptos


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    upstream = pathlib.Path(sys.argv[1])
    binary = sys.argv[2]
    repo = pathlib.Path(__file__).resolve().parent.parent

    server_js = (upstream / "server.js").read_text(encoding="utf-8")
    block = re.search(r"const special = \{(.*?)\}", server_js, re.S)
    special = dict(re.findall(r"'([a-zA-Z0-9_]+\.js)':\s*'([^']+)'", block.group(1))) if block else {}

    routes = [l.split(" ", 1) for l in subprocess.check_output([binary, "--list-routes"], text=True).splitlines()]
    problems, skipped, checked = [], [], 0
    for ident, route in routes:
        if ident in KNOWN_DIFFERENCES:
            skipped.append(f"{ident}: {KNOWN_DIFFERENCES[ident]}")
            continue
        up_name = UPSTREAM_FILE_ALIASES.get(ident, ident)
        up_file = upstream / "module" / f"{up_name}.js"
        if not up_file.exists():
            problems.append(f"{ident}: 上游没有这个模块（module/{up_name}.js）")
            continue
        want = special.get(f"{up_name}.js") or "/" + up_name.replace("_", "/")
        if route != want:
            problems.append(f"{ident}: 路由是 {route}，上游规则应当是 {want}")
        ours_file = repo / "src" / "module" / f"{ident}.rs"
        u_uris, u_crypto = upstream_info(up_file)
        o_uris, o_crypto = ours_info(ours_file)
        checked += 1
        for uri in sorted(o_uris - u_uris):
            problems.append(f"{ident}: 请求路径 {uri} 在上游源码里没有出现（上游有：{sorted(u_uris) or '无'}）")
        if u_crypto:  # 上游用 createOption 时才比较加密方式
            for c in sorted(o_crypto - u_crypto):
                problems.append(f"{ident}: 加密方式 {c or '默认'} 在上游里没有出现（上游有：{sorted(x or '默认' for x in u_crypto)}）")

    print(f"检查了 {len(routes)} 个路由，其中 {checked} 个做了请求路径和加密方式的逐项对照。")
    for s in skipped:
        print(f"  跳过（有意不同）：{s}")
    if problems:
        print(f"\n发现 {len(problems)} 处和上游不一致：")
        for p in problems:
            print("  ✗", p)
        return 1
    print("全部与上游一致。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
