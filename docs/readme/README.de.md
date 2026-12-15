# LLM-BAR

Eine schlanke Windows-App für den Infobereich, die zeigt, wie viel von den Nutzungslimits deiner KI-Programmiertools übrig ist — Claude, Codex, Gemini (über agy), das Claude/GPT-Kontingent in agy und Grok Build — an einem Ort, direkt neben der Uhr.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="LLM-BAR-Karte mit Nutzungsbalken, Reset-Countdowns und Tempo" width="300"/>
  <img src="../settings-language.png" alt="Einstellungen, Sprachliste" width="300"/>
</p>

## Funktionen

- **Symbol im Infobereich** mit dem niedrigsten verbleibenden Prozentsatz; grün / gelb / rot mit eigenen Schwellenwerten.
- **Karte** (Linksklick oder `Ctrl+Shift+U`): eine Kachel pro Tool mit dem 5-Stunden- und Wochenfenster, Balken, Reset-Countdowns und modellspezifischen Zusatzlimits (z. B. ein eigenes wöchentliches Fable-Limit in höheren Claude-Tarifen).
- **Tempo**: wie viele Prozentpunkte du im Vergleich zur erwarteten Nutzung für die im Zeitfenster verstrichene Zeit voraus oder zurück liegst.
- **Nutzungsverlauf**: Diagramm der verbleibenden Prozentwerte für die letzten 24 Stunden oder 7 Tage. Die Werte werden nur lokal auf Ihrem Computer für 8 Tage gespeichert.
- **Dienststatus**: eine Warnung auf der Kachel, wenn Claude, OpenAI oder Cursor auf ihren öffentlichen Statusseiten eine Störung melden.
- **Einstellungen** im selben rahmenlosen Fenster: welches Limit das Symbol steuert (5 Stunden, Woche oder der niedrigere Wert), welche Fenster die Karte anzeigt, Farbschwellen mit Vorschau, Tools, automatisches Aktualisierungsintervall, Start mit Windows, Tastenkombination.
- **18 Sprachen**, standardmäßig entsprechend der Windows-Anzeigesprache: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **`limit`-Befehl** für Skripte und Agenten: `limit` gibt eine Tabelle aus, `limit --json` gibt JSON aus. `limit --check 20` endet mit Code 10, wenn ein Limit unter 20 % liegt (mit `--tool claude` wird nur ein Tool geprüft).
- Eine einzige native ausführbare Datei (Rust, egui). Kein Python, kein WebView, kein Installer erforderlich.

## Wie die Limits ausgelesen werden

LLM-BAR fragt das **eigene Kommandozeilen-Tool** jedes Dienstes in einer verborgenen Konsole ab (es erscheint zu keinem Zeitpunkt ein Fenster). Die App **ruft kein Modell auf, verbraucht keine Tokens und liest keine Zugangsdaten aus** — die CLIs übernehmen die Authentifizierung selbst.

| Tool | Quelle |
|---|---|
| Claude | `claude -p /usage` (Hooks und MCP-Server für die Abfrage deaktiviert) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (ein Aufruf, aufgeteilt in die beiden Kontingentgruppen) |
| Grok Build (ehemals Cursor) | `grok usage --json`, mit Fallback auf `grok agent stdio` → `_x.ai/billing` |

Nicht installierte Tools sind in den Einstellungen deaktiviert und gesperrt. Die einzigen Netzwerkanfragen, die die App selbst stellt, gehen an die öffentlichen Statusseiten (`status.claude.com`, `status.openai.com`, `status.cursor.com`) und lassen sich abschalten.

## Installation

Lade `LLM-BAR-<version>-windows-x64.zip` unter [Releases](https://github.com/cangumus0/LLM-BAR/releases) herunter, entpacke das Archiv an einem beliebigen Ort und starte `ai-limit.exe`. Aktiviere bei Bedarf **Mit Windows starten** in den Einstellungen. Die ausführbaren Dateien sind noch nicht code-signiert, daher fragt Windows SmartScreen beim ersten Start möglicherweise nach einer Bestätigung.

## Kompilieren

Erfordert Rust (stable, MSVC-Toolchain) unter Windows.

```powershell
cargo build --release
```

Dabei entstehen `target\release\ai-limit.exe` (die App für den Infobereich) und `target\release\limit.exe` (das Konsolentool). Starte `ai-limit.exe` und aktiviere bei Bedarf **Mit Windows starten** in den Einstellungen. Die Einstellungen werden unter `%APPDATA%\AI Limitleri\ayar.json` gespeichert.

```powershell
cargo test
```

## Status

Privates Projekt, nur für Windows. Die Unterstützung für Grok Build richtet sich nach dem von CodexBar dokumentierten CLI-Ausgabeformat und wurde noch nicht mit einem Live-Konto getestet. Alle Übersetzungen außer Türkisch wurden maschinell erstellt (Gemini); Korrekturen sind willkommen.

## Danksagung & Quellen

LLM-BAR baut auf den Ideen dieser Projekte auf:

- **[CodexBar](https://github.com/steipete/CodexBar)** von Peter Steinberger (MIT) — die ursprüngliche macOS-Menüleisten-App, die KI-Programmierlimits im Blick behält. Deren Anbieter-Dokumentation (insbesondere wie Grok Build / Cursor und die Grok-CLI die Nutzung ausgeben) war die Grundlage für unsere Reader.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — die Windows-Portierung von CodexBar. Übernommene Ideen: die Tempo-Anzeige, die globale Tastenkombination, Statusprüfungen der Anbieter, die Übernahme der Windows-Anzeigesprache sowie ein gegliedertes Einstellungsfenster.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Logos von Claude und OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Logos von Gemini, Antigravity und Grok.
- Entwickelt mit [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) und [ureq](https://github.com/algesten/ureq).

Es wurde kein Code aus CodexBar oder Win-CodexBar kopiert; die Lizenzen der mitgelieferten Assets findest du in [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Produktnamen und Logos sind Marken ihrer jeweiligen Eigentümer und dienen ausschließlich zur Kennzeichnung der jeweiligen Dienste.

## Lizenz

[MIT](../../LICENSE)
