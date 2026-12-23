#!/usr/bin/env bash
# 一键安装 PengVIn 简体中文汉化补丁与自动更新脚本
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn"
ZH_DIR="$DATA_DIR/pengvin-zh"

if [[ ! -d "$DATA_DIR" ]]; then
  echo "未检测到 $DATA_DIR，请先按官方指引安装一次 PengVIn。" >&2
  exit 1
fi

mkdir -p "$ZH_DIR"
cp -f "$REPO_DIR/patches/pengvin-core/custom-031.patch" "$ZH_DIR/custom-031.patch"
cp -f "$REPO_DIR/scripts/pengvin-zh-update.sh" "$ZH_DIR/pengvin-zh-update.sh"
cp -f "$REPO_DIR/scripts/sync.sh" "$ZH_DIR/sync.sh"
cp -f "$REPO_DIR/scripts/check-release.sh" "$ZH_DIR/check-release.sh"
chmod +x "$ZH_DIR/pengvin-zh-update.sh" "$ZH_DIR/sync.sh" "$ZH_DIR/check-release.sh"

echo "已部署汉化补丁与更新脚本至: $ZH_DIR"
echo "正在执行本地重编译与安装（首次构建可能需要数分钟）…"
exec bash "$ZH_DIR/pengvin-zh-update.sh" --force
