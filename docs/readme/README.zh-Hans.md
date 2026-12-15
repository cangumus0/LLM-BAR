# LLM-BAR

一款小巧的 Windows 系统托盘应用，在时钟旁一站式显示你的 AI 编程工具还剩多少使用额度——支持 Claude、Codex、Gemini（通过 agy）、agy 中的 Claude/GPT 额度以及 Grok Build。

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="显示用量进度条、重置倒计时与消耗节奏的 LLM-BAR 卡片" width="300"/>
  <img src="../settings-language.png" alt="设置，语言列表" width="300"/>
</p>

## 功能特性

- **托盘图标**：显示最低剩余百分比，并按自定义阈值切换绿 / 黄 / 红颜色。
- **悬浮卡片**（左键点击或 `Ctrl+Shift+U`）：每个工具一张卡片，展示 5 小时与每周周期、用量进度条、重置倒计时以及特定模型的额外额度（例如更高阶 Claude 方案中单独的 Fable 每周额度）。
- **消耗节奏**：对比当前周期已过时间的预期用量，显示你超前或落后了多少个百分点。
- **使用历史**：展示最近 24 小时或 7 天剩余百分比的图表。百分比数据仅保存在本机，保留 8 天。
- **服务状态**：当 Claude、OpenAI 或 Cursor 在官方状态页报告故障时，在对应卡片上显示警告。
- **设置**（位于同一个无边框窗口内）：决定图标显示的额度（5 小时、每周或取较低者）、卡片显示的周期、带预览的颜色阈值、启用工具、自动刷新间隔、随 Windows 启动、快捷键。
- **18 种语言**，默认跟随 Windows 显示语言：Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **面向脚本与智能体的 `limit` 命令**：`limit` 输出表格，`limit --json` 输出 JSON。`limit --check 20` 在任一限额低于 20% 时以退出码 10 退出（添加 `--tool claude` 可仅检查单个工具）。
- 单个原生可执行文件（Rust、egui）。无需 Python、无需 WebView、无需安装程序。

## 额度读取方式

LLM-BAR 会在隐藏控制台中调用各工具**自带的命令行程序**查询用量（全程不会弹出任何窗口）。它**不调用模型、不消耗 Token，也不读取你的凭据**——认证完全由各 CLI 自行处理。

| 工具 | 数据来源 |
|---|---|
| Claude | `claude -p /usage`（查询时禁用 hooks 和 MCP 服务器） |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage`（单次调用，拆分为两组额度） |
| Grok Build（原 Cursor） | `grok usage --json`，回退至 `grok agent stdio` → `_x.ai/billing` |

未安装的工具会在设置中处于关闭且锁定状态。应用自身发起的唯一网络请求是访问公开状态页（`status.claude.com`、`status.openai.com`、`status.cursor.com`），且可随时关闭。

## 安装

从 [Releases](https://github.com/cangumus0/LLM-BAR/releases) 下载 `LLM-BAR-<version>-windows-x64.zip`，解压到任意目录并运行 `ai-limit.exe`。如需开机自启，可在设置中打开 **随 Windows 启动**。可执行文件尚未进行代码签名，首次运行时 Windows SmartScreen 可能会提示确认。

## 构建

需要 Windows 环境下的 Rust（stable，MSVC 工具链）。

```powershell
cargo build --release
```

构建后会生成 `target\release\ai-limit.exe`（托盘应用）和 `target\release\limit.exe`（命令行工具）。运行 `ai-limit.exe`，可按需在设置中开启 **随 Windows 启动**。配置文件保存在 `%APPDATA%\AI Limitleri\ayar.json`。

```powershell
cargo test
```

## 项目状态

个人项目，仅支持 Windows。Grok Build 支持基于 CodexBar 记录的 CLI 输出格式实现，尚未在真实账号上验证。除土耳其语外的翻译均为机器翻译（Gemini），欢迎提交修正。

## 致谢

LLM-BAR 站在以下项目的肩膀上：

- **[CodexBar](https://github.com/steipete/CodexBar)** by Peter Steinberger (MIT) — 最初让 AI 编程额度常驻可见的 macOS 菜单栏应用。其各服务商文档（尤其是 Grok Build / Cursor 与 Grok CLI 的用量上报方式）为我们编写读取模块提供了指引。
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — CodexBar 的 Windows 移植版。我们从中借鉴了消耗节奏指示器、全局快捷键、服务商状态检查、跟随 Windows 显示语言以及分区式设置窗口等思路。
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude 和 OpenAI 图标。
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini、Antigravity 和 Grok 图标。
- 基于 [egui / eframe](https://github.com/emilk/egui)、[tray-icon](https://github.com/tauri-apps/tray-icon)、[global-hotkey](https://github.com/tauri-apps/global-hotkey)、[resvg](https://github.com/linebender/resvg) 和 [ureq](https://github.com/algesten/ureq) 构建。

未从 CodexBar 或 Win-CodexBar 复制任何代码；随附资源的许可信息见 [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)。产品名称与图标均为各自所有者的商标，仅用于标识对应服务。

## 许可证

[MIT](../../LICENSE)
