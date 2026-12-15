# LLM-BAR

一款小巧的 Windows 系統匣應用程式，在時鐘旁集中顯示你的 AI 開發工具還剩多少使用額度——支援 Claude、Codex、Gemini（透過 agy）、agy 內的 Claude/GPT 額度以及 Grok Build。

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="顯示用量進度條、重置倒數與消耗節奏的 LLM-BAR 卡片" width="300"/>
  <img src="../settings-language.png" alt="設定、語言清單" width="300"/>
</p>

## 功能特色

- **系統匣圖示**：顯示最低剩餘百分比，並依自訂門檻切換綠 / 黃 / 紅色彩。
- **卡片**（滑鼠左鍵點擊或 `Ctrl+Shift+U`）：每個工具一個區塊，顯示 5 小時與每週週期、用量進度條、重置倒數，以及特定模型的額外限額（例如高階 Claude 方案中獨立的 Fable 每週限額）。
- **消耗節奏**：依目前週期已經過的時間對照預期用量，顯示你領先或落後了幾個百分點。
- **使用紀錄**：顯示最近 24 小時或 7 天剩餘百分比的圖表。百分比僅儲存在您的電腦上，保留 8 天。
- **服務狀態**：當 Claude、OpenAI 或 Cursor 在公開狀態頁面回報異常時，於對應區塊顯示警告。
- **設定**（位於同一個無邊框視窗內）：決定圖示顯示的額度（5 小時、每週或取較低者）、卡片顯示的週期、附預覽的色彩門檻、工具開關、自動重新整理間隔、隨 Windows 啟動、快捷鍵。
- **18 種語言**，預設跟隨 Windows 顯示語言：Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **供腳本與代理人使用的 `limit` 指令**：`limit` 輸出表格，`limit --json` 輸出 JSON。`limit --check 20` 會在任一額度低於 20% 時以結束代碼 10 結束（加上 `--tool claude` 可僅檢查單一工具）。
- 單一原生執行檔（Rust、egui）。無需 Python、無需 WebView、無需安裝程式。

## 額度讀取方式

LLM-BAR 會在隱藏主控台中呼叫各工具**自身的命令列工具**來查詢用量（完全不會跳出任何視窗）。它**不會呼叫模型、不會消耗 Token，也不會讀取你的憑證**——驗證完全由各 CLI 自行處理。

| 工具 | 來源 |
|---|---|
| Claude | `claude -p /usage`（查詢時停用 hooks 與 MCP 伺服器） |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage`（單次呼叫，拆分為兩組額度） |
| Grok Build（原 Cursor） | `grok usage --json`，備援改用 `grok agent stdio` → `_x.ai/billing` |

未安裝的工具會在設定中呈現關閉且鎖定狀態。應用程式本身發出的唯一網路請求是存取公開狀態頁面（`status.claude.com`、`status.openai.com`、`status.cursor.com`），且可自行關閉。

## 安裝

從 [Releases](https://github.com/cangumus0/LLM-BAR/releases) 下載 `LLM-BAR-<version>-windows-x64.zip`，解壓縮至任意位置並執行 `ai-limit.exe`。需要開機自動啟動的話，可在設定中開啟 **隨 Windows 啟動**。執行檔尚未進行程式碼簽章，首次啟動時 Windows SmartScreen 可能會要求確認。

## 建置

需要 Windows 上的 Rust（stable、MSVC 工具鏈）。

```powershell
cargo build --release
```

這會產出 `target\release\ai-limit.exe`（系統匣應用程式）與 `target\release\limit.exe`（主控台工具）。執行 `ai-limit.exe`，可視需要在設定中啟用 **隨 Windows 啟動**。設定檔儲存於 `%APPDATA%\AI Limitleri\ayar.json`。

```powershell
cargo test
```

## 狀態

個人專案，僅支援 Windows。Grok Build 支援係依據 CodexBar 文件中記載的 CLI 輸出格式實作，尚未在實際帳號上測試。土耳其語以外的翻譯皆為機器翻譯（Gemini），歡迎協助指正。

## 致謝

LLM-BAR 站在以下專案的肩膀上：

- **[CodexBar](https://github.com/steipete/CodexBar)** by Peter Steinberger (MIT) — 最初讓 AI 開發額度隨時可見的 macOS 選單列應用程式。其各服務供應商文件（特別是 Grok Build / Cursor 與 Grok CLI 的用量回報格式）引導了我們實作讀取器。
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — CodexBar 的 Windows 移植版。我們從中汲取了消耗節奏指示器、全域快捷鍵、服務供應商狀態檢查、跟隨 Windows 顯示語言，以及分區式設定視窗等構想。
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude 與 OpenAI 標誌。
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini、Antigravity 與 Grok 標誌。
- 使用 [egui / eframe](https://github.com/emilk/egui)、[tray-icon](https://github.com/tauri-apps/tray-icon)、[global-hotkey](https://github.com/tauri-apps/global-hotkey)、[resvg](https://github.com/linebender/resvg) 與 [ureq](https://github.com/algesten/ureq) 建置。

未從 CodexBar 或 Win-CodexBar 複製任何程式碼；隨附素材的授權條款請見 [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)。產品名稱與標誌皆為各所屬權利人之商標，僅用於識別各項服務。

## 授權條款

[MIT](../../LICENSE)
