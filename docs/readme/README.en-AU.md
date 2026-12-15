# LLM-BAR

A tiny Windows tray app that shows how much of your AI coding tools' usage limits is left — Claude, Codex, Gemini (via agy), the Claude/GPT quota in agy, and Grok Build — all in one spot, next to the clock.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="LLM-BAR card with usage bars, reset countdowns and pace" width="300"/>
  <img src="../settings-language.png" alt="Settings, language list" width="300"/>
</p>

## Features

- **Tray icon** showing the lowest remaining percentage; green / yellow / red with your own thresholds.
- **Card** (left-click or `Ctrl+Shift+U`): one tile per tool with the 5-hour and weekly windows, bars, reset countdowns and model-specific extra limits (e.g. a separate Fable weekly limit on higher Claude plans).
- **Pace**: how many points ahead or behind the expected usage you are for the time elapsed in the window.
- **Usage history**: a chart of the remaining percentages for the last 24 hours or 7 days. Percentages are kept only on your computer, for 8 days.
- **Service status**: a warning on the tile when Claude, OpenAI or Cursor report an incident on their public status pages.
- **Settings** in the same borderless window: which limit drives the icon (5-hour, weekly or whichever is lower), which windows the card shows, colour thresholds with preview, tools, auto-refresh interval, start with Windows, hotkey.
- **18 languages**, following the Windows display language by default: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **`limit` command** for scripts and agents: `limit` prints a table, `limit --json` prints JSON. `limit --check 20` exits with code 10 when a limit is below 20% (add `--tool claude` to check one tool).
- A single native executable (Rust, egui). No Python, no WebView, no installer needed.

## How the limits are read

LLM-BAR asks each tool's **own command-line tool** for its usage in a hidden console (no window ever pops up). It **does not call a model, does not spend tokens and does not read your credentials** — the CLIs handle authentication themselves.

| Tool | Source |
|---|---|
| Claude | `claude -p /usage` (hooks and MCP servers disabled for the query) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (one call, split into the two quota groups) |
| Grok Build (formerly Cursor) | `grok usage --json`, falling back to `grok agent stdio` → `_x.ai/billing` |

Tools that aren't installed are switched off and locked in Settings. The only network requests the app itself makes are to the public status pages (`status.claude.com`, `status.openai.com`, `status.cursor.com`), and they can be turned off.

## Install

Download `LLM-BAR-<version>-windows-x64.zip` from [Releases](https://github.com/cangumus0/LLM-BAR/releases), unzip it wherever you like and run `ai-limit.exe`. Turn on **Start with Windows** in Settings if you'd like. The executables aren't code-signed yet, so Windows SmartScreen may ask for confirmation on first launch.

## Build

Requires Rust (stable, MSVC toolchain) on Windows.

```powershell
cargo build --release
```

This produces `target\release\ai-limit.exe` (the tray app) and `target\release\limit.exe` (the console tool). Run `ai-limit.exe`; enable **Start with Windows** in Settings if you'd like. Settings are stored in `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Status

Personal project, Windows only. Grok Build support follows the CLI output format documented by CodexBar and hasn't been tested against a live account yet. Translations other than Turkish were machine-translated (Gemini); corrections are welcome.

## Credits & thanks

LLM-BAR stands on the shoulders of these projects:

- **[CodexBar](https://github.com/steipete/CodexBar)** by Peter Steinberger (MIT) — the original macOS menu bar app that keeps AI coding limits visible. Its provider documentation (notably how Grok Build / Cursor and the Grok CLI report usage) guided our readers.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — the Windows port of CodexBar. Ideas taken from it: the pace indicator, the global hotkey, provider status checks, following the Windows display language, and a sectioned settings window.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude and OpenAI logos.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini, Antigravity and Grok logos.
- Built with [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) and [ureq](https://github.com/algesten/ureq).

No code was copied from CodexBar or Win-CodexBar; see [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) for the licences of bundled assets. Product names and logos are trademarks of their respective owners and are used only to identify each service.

## Licence

[MIT](../../LICENSE)
