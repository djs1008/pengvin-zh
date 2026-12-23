#!/bin/bash
# PengVIn 汉化版自动更新：拉上游源码 -> 重新应用汉化补丁 -> 本地构建安装。
# 失败（补丁冲突/构建失败）时不破坏现有可用版本：构建在独立目录完成，
# 本地构建+安装成功前不触碰已安装版本；全程写日志，可选桌面通知。
#
# 用法：
#   pengvin-zh-update.sh              # 检查并更新（无新版直接退出）
#   pengvin-zh-update.sh --force      # 无新版也重新构建
#   pengvin-zh-update.sh --unstable   # 跟 unstable 通道（启动器按钮传入）
#   pengvin-zh-update.sh --from-launcher  # 启动器「更新」按钮调用（同默认）
#
# 可配置（环境变量或改下面默认值）：
#   PENGVIN_PATCH   汉化补丁路径
#   PENGVIN_ZH_LOG  日志文件
set -uo pipefail

PATCH="${PENGVIN_PATCH:-${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/pengvin-zh/custom-031.patch}"
LOG="${PENGVIN_ZH_LOG:-$HOME/.local/state/pengvin-zh/update.log}"
STATE_DIR="$(dirname "$LOG")"
LOCK="$STATE_DIR/update.lock"
FORCE=0
UNSTABLE=0
LAUNCHER=0
LOCAL=0
for arg in "$@"; do
  case "$arg" in
    --rebuild-current) LOCAL=1; FORCE=1 ;;
    --force) FORCE=1 ;;
    --unstable) UNSTABLE=1 ;;
    --from-launcher) LAUNCHER=1 ;;
    *) echo "未知参数: $arg" >&2; exit 2 ;;
  esac
done

mkdir -p "$STATE_DIR" || exit 1
if ((LAUNCHER)); then
  exec > >(tee -a "$LOG") 2>&1
else
  exec >>"$LOG" 2>&1 || exit 1
fi
unset RAD_HOME
echo "===== $(date '+%F %T') pengvin-zh-update 开始 ====="

notify() { command -v notify-send >/dev/null && notify-send "PengVIn 汉化更新" "$1" || true; }
fail() { echo "失败: $1"; notify "更新失败。详见日志 $LOG"; exit 1; }

# 幂等：同一时间只跑一个
exec 9>"$LOCK"
flock -n 9 || { echo "已有更新在运行，退出"; exit 0; }

DATA="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn"
BASE="$DATA/pengvin-zh"
export RUST_TEST_THREADS=1
export PATH="$HOME/.radicle/bin:$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
exec 8>>"$DATA/update.lock"
flock -n 8 || fail "PengVIn 正在更新"
[[ ! -e "$DATA/.zh-recovery" ]] || fail "检测到上次安装中断，保留恢复副本，暂停更新"
if ((LOCAL == 0)); then echo "正在同步 Radicle 并核对签名版本…"; fi
if ((LOCAL == 0)) && ! bash "$BASE/sync.sh"; then
  echo "远程同步失败，保留当前版本"
  exit 75
fi
args=()
branch=main
if ((UNSTABLE)); then args+=(--unstable); branch=unstable; fi
TARGET="$(bash "$BASE/check-release.sh" --check "${args[@]}")" || fail "签名检查失败"
[[ "$TARGET" =~ ^[0-9a-f]{40}$ ]] || fail "无效的版本号"
BEFORE=$(awk '{print $2}' "$DATA/current/channel" 2>/dev/null || true)
if ((LOCAL)); then
  [[ "$TARGET" == "$BEFORE" ]] || fail "本机签名版本与已安装版本不同，未执行重编译"
fi
echo "当前 $BEFORE，上游 $TARGET ($branch)"
if [[ "$BEFORE" == "$TARGET" && $FORCE == 0 && -x "$DATA/current/pengvin" ]]; then
  echo "已是最新，无需更新"; exit 0
fi
[[ -f "$PATCH" ]] || fail "补丁不存在"
STORE="$HOME/.radicle/storage/z2K8fticzSEZb5PF9YDFk2GHY3V3b"
WORK=$(mktemp -d "$BASE/build-XXXXXXXX") || fail "无法创建工作目录"
cleanup() { cd "$BASE"; [[ "$WORK" == "$BASE"/build-???????? ]] && rm -rf -- "$WORK"; }
trap cleanup EXIT
git clone -qn "$STORE" "$WORK/source" || fail "复制源码失败"
REPO="$WORK/source"
cd "$REPO" && git checkout -q --detach "$TARGET" || fail "检出版本失败"
git apply --index "$PATCH" || fail "新版与定制补丁冲突，保留当前版本"
# 构建安装：直接构建打过补丁的本地源码，再安装这份产物。
# 注意不要用 ./install.sh install——它会另外检出官方签名版本编译，汉化不会进产物。
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn"
mkdir -p "$DATA"
echo "开始本地构建（cargo build --release -p pengvin）…"
export CARGO_TARGET_DIR="$DATA/target"
busy() {
  if ((LAUNCHER)); then
    pgrep -a -u "$UID" -x pengvin | grep -v ' gui$' >/dev/null
  else
    pgrep -u "$UID" -x pengvin >/dev/null
  fi
}
if busy; then echo "程序正在使用，推迟到下次更新"; exit 0; fi
cargo build --release --locked -p pengvin || fail "主程序编译失败"
cargo test --release --locked -p pengvin-loader --lib rain:: || fail "天气测试失败"
cargo test --release --locked -p cac-ui --lib || fail "换装界面测试失败"
BUILT_MODS=()
for pkg in cheat-menu villain-wear spotify-radio radio-volume; do
  case "$pkg" in
    *) [[ -d "$DATA/mods/$pkg" ]] || continue ;;
  esac
  cargo build --release --locked -p "$pkg" || fail "$pkg 编译失败"
  BUILT_MODS+=("$pkg")
done
if busy; then echo "程序正在使用，推迟到下次更新"; exit 0; fi
cargo test --release --locked -p radio-volume -p spotify-radio --lib || fail "电台测试失败"
# Only switch after tests. Keep the previous release and mod state until verified.
SNAP="$DATA/.zh-recovery"
OLD=$(readlink "$DATA/current") || fail "当前版本链接异常"
[[ "$OLD" =~ ^versions/[a-zA-Z0-9._-]+$ && -x "$DATA/$OLD/pengvin" ]] || fail "当前版本路径异常"
if busy; then echo "程序正在使用，推迟安装"; exit 0; fi
mkdir -m700 "$SNAP" || fail "无法创建恢复目录"
cp -a --reflink=auto "$DATA"/{current,mods,mod-builds} "$SNAP/" || fail "备份未完成，未修改当前版本"
rollback() {
  trap - EXIT
  trap '' TERM INT HUP
  echo "安装异常，恢复 $OLD"
  for name in mods mod-builds; do
    if [[ -e "$DATA/$name" ]]; then
      mv -T "$DATA/$name" "$SNAP/failed-$name" || return 1
    fi
    mv -T "$SNAP/$name" "$DATA/$name" || return 1
  done
  mv -Tf "$SNAP/current" "$DATA/current" || return 1
  mv -T "$SNAP" "$WORK/failed-state" || return 1
  echo "已恢复前一版本和 MOD"
}
trap 'rollback || echo "自动恢复未完成，保留 $SNAP"; cleanup' EXIT
trap 'exit 1' TERM INT HUP
"$DATA/target/release/pengvin" install --source "$REPO" 2>&1 | tee "$WORK/install.log" || fail "主程序安装失败"
if grep -q 'was not installed' "$WORK/install.log"; then fail "MOD 安装失败"; fi
cmp -s "$DATA/target/release/pengvin" "$DATA/current/pengvin" || fail "安装产物不一致"
"$DATA/current/pengvin" --version || fail "新版本自检失败"
printf '%s %s\n' "$branch" "$TARGET" > "$DATA/current/channel" || fail "记录版本失败"
trap cleanup EXIT
trap - TERM INT HUP
mv -T "$SNAP" "$WORK/previous-state" || fail "已安装，恢复目录需要检查"
echo "更新成功: $TARGET（汉化已重新应用）"
notify "已更新到已验证版本，汉化保留"
