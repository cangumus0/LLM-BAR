# LLM-BAR

A tiny Windows tray app that shows how much of your AI coding tools' usage limits is left — Claude, Codex, Gemini (via agy), the Claude/GPT quota in agy, and Grok Build — in one place, next to the clock.

[Türkçe](#türkçe) · [Credits](#credits--thanks)

<p>
  <img src="docs/card.png" alt="LLM-BAR card with usage bars, reset countdowns and pace" width="300"/>
  <img src="docs/settings-language.png" alt="Settings, language list" width="300"/>
</p>

## Features

- **Tray icon** with the lowest remaining percentage; green / yellow / red with your own thresholds.
- **Card** (left-click or `Ctrl+Shift+U`): one tile per tool with the 5-hour and weekly windows, bars, reset countdowns and model-specific extra limits (e.g. a separate Fable weekly limit on higher Claude plans).
- **Pace**: how many points ahead or behind the expected usage you are for the time elapsed in the window.
- **Service status**: a warning on the tile when Claude, OpenAI or Cursor report an incident on their public status pages.
- **Settings** in the same borderless window: which limit drives the icon (5-hour, weekly or whichever is lower), which windows the card shows, colour thresholds with preview, tools, auto refresh interval, start with Windows, hotkey.
- **18 languages**, following the Windows display language by default: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **`limit` command** for scripts and agents: `limit` prints a table, `limit --json` prints JSON.
- A single native executable (Rust, egui). No Python, no WebView, no installer needed.

## How the limits are read

LLM-BAR asks each tool's **own command-line tool** for its usage, in a hidden console (no window ever appears). It **does not call a model, does not spend tokens and does not read your credentials** — the CLIs handle authentication themselves.

| Tool | Source |
|---|---|
| Claude | `claude -p /usage` (hooks and MCP servers disabled for the query) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (one call, split into the two quota groups) |
| Grok Build (formerly Cursor) | `grok usage --json`, falling back to `grok agent stdio` → `_x.ai/billing` |

Tools that are not installed are switched off and locked in Settings. The only network requests the app itself makes are to the public status pages (`status.claude.com`, `status.openai.com`, `status.cursor.com`), and they can be turned off.

## Build

Requires Rust (stable, MSVC toolchain) on Windows.

```powershell
cargo build --release
```

This produces `target\release\ai-limit.exe` (the tray app) and `target\release\limit.exe` (the console tool). Run `ai-limit.exe`; enable **Start with Windows** in Settings if you like. Settings are stored in `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Status

Personal project, Windows only. Grok Build support follows the CLI output format documented by CodexBar and has not been tested against a live account yet. Translations other than Turkish were machine-translated (Gemini); corrections are welcome. Arabic is shaped correctly but laid out left-to-right, because egui has no full bidi support yet.

## Credits & thanks

LLM-BAR stands on the shoulders of these projects:

- **[CodexBar](https://github.com/steipete/CodexBar)** by Peter Steinberger (MIT) — the original macOS menu bar app that keeps AI coding limits visible. Its provider documentation (notably how Grok Build / Cursor and the Grok CLI report usage) guided our readers.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — the Windows port of CodexBar. Ideas taken from it: the pace indicator, the global hotkey, provider status checks, following the Windows display language, and a sectioned settings window.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude and OpenAI logos.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini, Antigravity and Grok logos.
- Built with [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) and [ureq](https://github.com/algesten/ureq).

No code was copied from CodexBar or Win-CodexBar; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the licences of bundled assets. Product names and logos are trademarks of their respective owners and are used only to identify each service.

## License

[MIT](LICENSE)

---

## Türkçe

Claude, Codex, Gemini (agy üzerinden), agy'deki Claude/GPT kotası ve Grok Build'in kalan kullanım limitlerini saatin yanında tek yerde gösteren küçük bir Windows uygulaması.

- **Simge:** en düşük kalan yüzde; eşiklerini kendin belirlediğin yeşil / sarı / kırmızı renk.
- **Kart** (sol tık ya da `Ctrl+Shift+U`): her araç için 5 saatlik ve haftalık pencereler, çubuklar, sıfırlanmaya kalan süre, modele özel ek limitler.
- **Tempo:** pencerede geçen süreye göre kullanımın kaç puan hızlı ya da yavaş gittiği.
- **Servis durumu:** Claude, OpenAI ya da Cursor arıza bildirirse kartta uyarı.
- **Ayarlar** aynı kenarlıksız pencerede, sekmeli: simgenin baktığı limit, kartta görünen pencereler, renk eşikleri, araçlar, otomatik yenileme, Windows açılınca başlat, kısayol, dil.
- **18 dil**, varsayılan olarak Windows'un dili.
- **`limit` komutu:** `limit` tablo, `limit --json` JSON verir.

Limitler her aracın **kendi komut satırı aracıyla**, görünmez bir konsolda okunur. **Model çağırmaz, token harcamaz, giriş bilgilerine dokunmaz.** Kurulu olmayan araçlar ayarlarda kapalı ve kilitlidir.

Derlemek için: `cargo build --release` (Windows, Rust stable MSVC).

Teşekkürler: [CodexBar](https://github.com/steipete/CodexBar) (Peter Steinberger, MIT) ve [Win-CodexBar](https://github.com/nesszer/Win-CodexBar) (MIT) bu projenin ilham ve kaynak noktasıdır; logolar [simple-icons](https://github.com/simple-icons/simple-icons) (CC0: Claude, OpenAI) ve [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT: Gemini, Antigravity, Grok).
