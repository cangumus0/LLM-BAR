# LLM-BAR

Una piccola app per l'area di notifica di Windows che mostra quanto resta dei limiti di utilizzo dei tuoi strumenti di sviluppo IA — Claude, Codex, Gemini (tramite agy), la quota Claude/GPT in agy e Grok Build — in un unico posto, accanto all'orologio.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Scheda LLM-BAR con barre di utilizzo, conti alla rovescia per il ripristino e ritmo" width="300"/>
  <img src="../settings-language.png" alt="Impostazioni, elenco delle lingue" width="300"/>
</p>

## Funzionalità

- **Icona nell'area di notifica** con la percentuale residua più bassa; verde / giallo / rosso in base alle tue soglie.
- **Scheda** (clic sinistro o `Ctrl+Shift+U`): un riquadro per strumento con le finestre da 5 ore e settimanale, barre, conti alla rovescia per il ripristino e limiti extra specifici per modello (ad esempio un limite settimanale separato per Fable nei piani Claude superiori).
- **Ritmo**: quanti punti sei avanti o indietro rispetto all'utilizzo atteso per il tempo trascorso nella finestra.
- **Cronologia di utilizzo**: grafico delle percentuali rimanenti delle ultime 24 ore o 7 giorni. Le percentuali sono conservate solo sul tuo computer per 8 giorni.
- **Stato dei servizi**: un avviso sul riquadro quando Claude, OpenAI o Cursor segnalano un disservizio sulle rispettive pagine pubbliche di stato.
- **Impostazioni** nella stessa finestra senza bordi: quale limite controlla l'icona (5 ore, settimanale o il più basso), quali finestre mostra la scheda, soglie di colore con anteprima, strumenti, intervallo di aggiornamento automatico, avvio con Windows, scorciatoia da tastiera.
- **18 lingue**, che seguono per impostazione predefinita la lingua di visualizzazione di Windows: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **Comando `limit`** per script e agenti: `limit` stampa una tabella, `limit --json` stampa JSON. `limit --check 20` esce con codice 10 quando un limite è inferiore al 20% (aggiungi `--tool claude` per controllare un solo strumento).
- Un singolo eseguibile nativo (Rust, egui). Niente Python, niente WebView, nessun programma di installazione richiesto.

## Come vengono letti i limiti

LLM-BAR interroga lo **strumento a riga di comando ufficiale** di ciascun servizio in una console nascosta (non compare mai alcuna finestra). **Non invoca alcun modello, non consuma token e non legge le tue credenziali** — l'autenticazione è gestita direttamente dalle CLI.

| Strumento | Origine |
|---|---|
| Claude | `claude -p /usage` (hook e server MCP disabilitati per la richiesta) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (una sola chiamata, suddivisa nei due gruppi di quota) |
| Grok Build (ex Cursor) | `grok usage --json`, con fallback su `grok agent stdio` → `_x.ai/billing` |

Gli strumenti non installati sono disattivati e bloccati nelle Impostazioni. Le uniche richieste di rete effettuate direttamente dall'app sono verso le pagine pubbliche di stato (`status.claude.com`, `status.openai.com`, `status.cursor.com`), e possono essere disattivate.

## Installazione

Scarica `LLM-BAR-<version>-windows-x64.zip` da [Releases](https://github.com/cangumus0/LLM-BAR/releases), estrailo dove preferisci ed esegui `ai-limit.exe`. Attiva **Avvia con Windows** nelle Impostazioni se lo desideri. Gli eseguibili non sono ancora firmati digitalmente, quindi Windows SmartScreen potrebbe chiedere conferma al primo avvio.

## Compilazione

Richiede Rust (stable, toolchain MSVC) su Windows.

```powershell
cargo build --release
```

Questo genera `target\release\ai-limit.exe` (l'app per l'area di notifica) e `target\release\limit.exe` (lo strumento da console). Avvia `ai-limit.exe`; attiva **Avvia con Windows** nelle Impostazioni se lo desideri. Le impostazioni sono salvate in `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Stato

Progetto personale, solo per Windows. Il supporto per Grok Build segue il formato di output della CLI documentato da CodexBar e non è ancora stato testato con un account reale. Le traduzioni diverse dal turco sono state tradotte automaticamente (Gemini); eventuali correzioni sono benvenute.

## Crediti e ringraziamenti

LLM-BAR nasce ispirandosi a questi progetti:

- **[CodexBar](https://github.com/steipete/CodexBar)** di Peter Steinberger (MIT) — l'app originale per la barra dei menu di macOS che tiene sott'occhio i limiti degli strumenti di sviluppo IA. La sua documentazione sui provider (in particolare come Grok Build / Cursor e la CLI di Grok riportano l'utilizzo) ha guidato i nostri parser.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — il porting per Windows di CodexBar. Idee riprese: l'indicatore di ritmo, la scorciatoia globale, i controlli di stato dei provider, l'adeguamento alla lingua di visualizzazione di Windows e una finestra delle impostazioni suddivisa in sezioni.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — loghi di Claude e OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — loghi di Gemini, Antigravity e Grok.
- Realizzato con [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) e [ureq](https://github.com/algesten/ureq).

Nessun codice è stato copiato da CodexBar o Win-CodexBar; consulta [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) per le licenze delle risorse incluse. I nomi di prodotti e i loghi sono marchi registrati dei rispettivi proprietari e sono usati esclusivamente per identificare ciascun servizio.

## Licenza

[MIT](../../LICENSE)
