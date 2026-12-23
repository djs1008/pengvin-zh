# PengVIn 简体中文汉化合集（PS5 DualSense 符号版）

面向 Linux（Arch Linux / KDE Plasma 等）平台 **PengVIn（GTA VI）** 的全套简体中文汉化补丁与工具合集，统一采用 **PS5 DualSense 按键提示**（`△ ○ × □ L1 R1 L2 R2`），并在游戏原生 HUD 缺少几何字形的场景自动回退为 `[三角] / [圆圈] / [方块]`。

## 包含内容

### 1. PengVIn 启动器与内置模组（`patches/pengvin-core/`）
通过 [custom-031.patch](patches/pengvin-core/custom-031.patch) 一次性提供：
- **PengVIn Launcher GUI** 完整简体中文界面与内置中文字体
- **Cheat Menu（修改器菜单）**：全菜单汉化 + PS5 按键提示 + 状态提示词中文化
- **Villain Wear（自由换装）**：全界面汉化 + 强制 PlayStation 按键风格 + CJK 字符换行修复 + 扩展中文字体
- **Spotify Radio / Radio Volume**：完整简体中文设置与提示
- 配套自动更新脚本 [pengvin-zh-update.sh](scripts/pengvin-zh-update.sh)：自动通过 Radicle 拉取官方签名版本 → 重新应用汉化补丁 → 编译测试通过后再原子替换，失败自动回滚

### 2. 第三方独立模组汉化文件（`mods-zh/`）
- **PandaMart & Pandakea**（`mods-zh/pandamart/`）：
  - 完整 `zh-CN.tsv` + 扩展动态规则 `shop_zh.rs`（覆盖车库属性裸键名、扣款/银行/BuckMe 报错、专车/直升机/船只/军火商/停车场/现金储藏点/衣柜/邮轮/保镖/贿赂等全量 HUD 提示）
  - 手机界面统一 PS5 按键符号，原生 HUD 自动转 `[三角]/[圆圈]/[方块]` 避免空白缺字
- **VISE**（`mods-zh/vise/`）：菜单与剧情节点补充汉化、修复文件夹界面的 `??` 乱码（适配 EFIGS 字库）
- **Kerosene**（`mods-zh/kerosene/`）：`zh-CN.ini`（PS5 按键）+ `mod.toml`
- **Mimi's Police / Garage Lens / District Logos Always**：各自 `mod.toml` 中文简介

### 3. GameSub Overlay Linux 适配补丁（`patches/tools/`）
- [gamesub-overlay-linux.patch](patches/tools/gamesub-overlay-linux.patch)：将原本仅支持 Windows 的 [gamesub-overlay](https://github.com/jimokulou2-ops/gamesub-overlay)（GTA VI 实时音频指纹中文字幕浮层）适配到 Linux：
  - 基于 PipeWire/PulseAudio（`pactl` + `parec`）的音频环回采集
  - Linux XDG 配置/缓存路径与原生 C++ `.so` 加载
  - KDE Plasma KWin Wayland 全屏游戏置顶穿透（`BypassWindowManagerHint`）

---

## 快速安装（PengVIn 启动器 + 内置 MOD）

前提：已按 PengVIn 官方指引完成首次安装（存在 `~/.local/share/PengVIn` 且已配置 Radicle）。

```bash
git clone https://github.com/djs1008/pengvin-zh.git
cd pengvin-zh
chmod +x install-pengvin-zh.sh
./install-pengvin-zh.sh
```

以后官方发布更新时，直接运行：

```bash
~/.local/share/PengVIn/pengvin-zh/pengvin-zh-update.sh
```

脚本会自动同步官方 Radicle 签名提交、重打汉化补丁并运行测试，验证通过后才会切换版本。

## 第三方 MOD 汉化应用说明

- **PandaMart / Pandakea**：将 `mods-zh/pandamart/port/` 下对应文件覆盖进 PandaMart 源码目录后，执行 `cargo build --frozen --profile quick` 并将 `libpandamart.so` 与 `mod.toml` 部署到 `~/Games/PengVIn/mods/pandamart/`。
- **VISE**：将 `mods-zh/vise/scripts/vise_phone_folder.luau` 与 `mod.toml` 放入 `~/Games/PengVIn/mods/vise/`；如需源码重编译，同步 `menu_zh_extra.inl`。
- **Kerosene / Mimi's Police / Garage Lens / District Logos Always**：将对应 `zh-CN.ini` 与 `mod.toml` 复制到各自模组目录即可。

## GameSub Overlay Linux 补丁应用说明

```bash
git clone https://github.com/jimokulou2-ops/gamesub-overlay.git
cd gamesub-overlay
git apply /path/to/pengvin-zh/patches/tools/gamesub-overlay-linux.patch
```

随后按 `pyproject.toml` 使用 `uv sync --no-dev` 安装 Python 3.12 依赖并编译 `upstream/gamesub/native` 即可在 Linux 下原生运行。

---

## 说明与致谢

- 本仓库仅包含汉化补丁、文本词库与 Linux 适配脚本，不包含任何游戏本体资源或闭源二进制。
- 感谢 PengVIn、PandaMart、VISE、Kerosene、GameSub / LocalizationPlus 及各位上游作者的开源工作。
