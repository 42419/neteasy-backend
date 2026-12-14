#!/usr/bin/env bash
# 一键恢复开发环境：Rust 工具链（micromamba）+ 上游 api-enhanced 的克隆。
# 沙箱可能被换成新启动的虚拟机，本地文件不一定保留，所以环境要能快速重建；
# 代码则靠频繁提交并推送到远端分支来保底。
#
# 用法：scripts/dev-setup.sh [工作目录，默认 /home/claude]
set -euo pipefail
WORK="${1:-/home/claude}"
export MAMBA_ROOT_PREFIX=/tmp/mamba

if [ ! -x /tmp/mamba/envs/rust/bin/cargo ]; then
  mkdir -p /tmp/mm
  curl -sL -o /tmp/mm.tar.bz2 https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.0.5-0.tar.bz2
  tar -xjf /tmp/mm.tar.bz2 -C /tmp/mm bin/micromamba
  /tmp/mm/bin/micromamba create -y -n rust -c conda-forge rust
  /tmp/mm/bin/micromamba clean -a -y >/dev/null 2>&1 || true   # 清掉下载缓存，省几个 G 磁盘
fi
# 参照源码：api-enhanced 的 fork（原仓库已被清空）
UPSTREAM_REPO="${UPSTREAM_REPO:-42419/api-enhanced}"
[ -d "$WORK/api-enhanced" ] || git clone -q --depth 1 "https://github.com/${UPSTREAM_REPO}.git" "$WORK/api-enhanced"
git -C "$WORK/api-enhanced" pull -q || true
echo "工具链：$(/tmp/mamba/envs/rust/bin/cargo --version)"
echo "用法：export PATH=/tmp/mamba/envs/rust/bin:\$PATH"
