# LLM-BAR

Claude、Codex、Gemini（agy 経由）、agy 内の Claude/GPT クォータ、Grok Build など、AI コーディングツールの残り使用上限を時計の横でまとめて確認できる軽量な Windows トレイアプリです。

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="使用量バー、リセットまでのカウントダウン、ペースを表示する LLM-BAR カード" width="300"/>
  <img src="../settings-language.png" alt="設定、言語一覧" width="300"/>
</p>

## 機能

- **トレイアイコン**: 残量が最も少ない割合を表示。ユーザー設定のしきい値に応じて緑・黄・赤に変化。
- **カード**（左クリックまたは `Ctrl+Shift+U`）: ツールごとにタイルを配置し、5 時間・週間ウィンドウ、使用量バー、リセットまでのカウントダウン、モデル別の追加上限（上位 Claude プランの Fable 週間上限など）を表示。
- **ペース**: ウィンドウ内の経過時間に対する想定使用量と比べて、何ポイント進んでいるか／遅れているかを表示。
- **使用履歴**: 過去24時間または7日間の残り割合のグラフ。データはお使いのコンピューター内にのみ8日間保存されます。
- **サービスステータス**: Claude、OpenAI、Cursor が公式ステータスページで障害を報告している場合、タイル上に警告を表示。
- **設定**（同じ枠なしウィンドウ内）: アイコン表示に使う上限（5 時間・週間・より低い方）、カードに表示するウィンドウ、プレビュー付きの色しきい値、対象ツール、自動更新間隔、Windows と一緒に起動、ホットキー。
- **18 言語に対応**（デフォルトでは Windows の表示言語に追従）: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **スクリプト・エージェント向け `limit` コマンド**: `limit` でテーブル出力、`limit --json` で JSON 出力。`limit --check 20` は上限が 20% 未満のときに終了コード 10 で終了します（1つのツールのみ確認する場合は `--tool claude` を追加）。
- 単一のネイティブ実行ファイル（Rust、egui）。Python、WebView、インストーラーは不要。

## 上限の取得方法

LLM-BAR は各ツールの**公式コマンドラインツール**を非表示のコンソールで呼び出して使用量を取得します（ウィンドウは一切表示されません）。**モデルの呼び出し、トークン消費、認証情報の読み取りは行いません** — 認証は各 CLI が独自に処理します。

| ツール | 取得元 |
|---|---|
| Claude | `claude -p /usage`（クエリ時は hooks と MCP サーバーを無効化） |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage`（1 回の呼び出しで 2 つのクォータグループに分割） |
| Grok Build（旧 Cursor） | `grok usage --json`（失敗時は `grok agent stdio` → `_x.ai/billing` にフォールバック） |

未インストールのツールは設定画面でオフかつロック状態になります。アプリ自体が行う通信は公開ステータスページ（`status.claude.com`、`status.openai.com`、`status.cursor.com`）へのリクエストのみで、オフにすることもできます。

## インストール

[Releases](https://github.com/cangumus0/LLM-BAR/releases) から `LLM-BAR-<version>-windows-x64.zip` をダウンロードし、任意のフォルダに展開して `ai-limit.exe` を実行してください。必要に応じて設定で **Windows と一緒に起動** をオンにします。実行ファイルはまだコード署名されていないため、初回起動時に Windows SmartScreen の確認が表示される場合があります。

## ビルド

Windows 上の Rust（stable、MSVC ツールチェーン）が必要です。

```powershell
cargo build --release
```

これにより `target\release\ai-limit.exe`（トレイアプリ）と `target\release\limit.exe`（コンソールツール）が生成されます。`ai-limit.exe` を実行し、必要に応じて設定で **Windows と一緒に起動** を有効にしてください。設定は `%APPDATA%\AI Limitleri\ayar.json` に保存されます。

```powershell
cargo test
```

## ステータス

個人プロジェクト、Windows 専用です。Grok Build 対応は CodexBar に記載されている CLI 出力形式に基づいて実装しており、実際のアカウントでの動作確認はまだ行っていません。トルコ語以外の翻訳は機械翻訳（Gemini）によるもので、修正の提案を歓迎します。

## クレジット・謝辞

LLM-BAR は以下のプロジェクトの知見と成果の上に成り立っています:

- **[CodexBar](https://github.com/steipete/CodexBar)** by Peter Steinberger (MIT) — AI コーディングの使用上限を常に確認できるオリジナルの macOS メニューバーアプリ。プロバイダーの仕様ドキュメント（特に Grok Build / Cursor や Grok CLI の使用量出力形式）がリーダー実装の指針になりました。
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — CodexBar の Windows 移植版。ペース表示、グローバルホットキー、プロバイダーのステータス確認、Windows 表示言語への追従、セクション分けされた設定ウィンドウなどのアイデアを取り入れています。
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude と OpenAI のロゴ。
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini、Antigravity、Grok のロゴ。
- [egui / eframe](https://github.com/emilk/egui)、[tray-icon](https://github.com/tauri-apps/tray-icon)、[global-hotkey](https://github.com/tauri-apps/global-hotkey)、[resvg](https://github.com/linebender/resvg)、[ureq](https://github.com/algesten/ureq) で構築されています。

CodexBar および Win-CodexBar のコードは一切コピーしていません。同梱アセットのライセンスについては [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) を参照してください。製品名およびロゴは各所有者の商標であり、各サービスの識別のみを目的として使用しています。

## ライセンス

[MIT](../../LICENSE)
