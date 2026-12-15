# LLM-BAR

Компактное приложение для трея Windows, которое показывает, сколько осталось от лимитов использования ваших ИИ-инструментов для разработки — Claude, Codex, Gemini (через agy), квоты Claude/GPT в agy и Grok Build — в одном месте, рядом с часами.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Карточка LLM-BAR со шкалами расхода, таймерами сброса и темпом" width="300"/>
  <img src="../settings-language.png" alt="Настройки, список языков" width="300"/>
</p>

## Возможности

- **Значок в трее** с наименьшим оставшимся процентом; зелёный / жёлтый / красный с настраиваемыми порогами.
- **Карточка** (левый клик или `Ctrl+Shift+U`): по одной плитке на инструмент с 5-часовым и недельным окнами, шкалами, обратным отсчётом до сброса и дополнительными лимитами для отдельных моделей (например, отдельный недельный лимит Fable на старших тарифах Claude).
- **Темп**: на сколько процентных пунктов вы опережаете ожидаемый расход или отстаёте от него с учётом времени, прошедшего в текущем окне.
- **История использования**: график оставшихся процентов за последние 24 часа или 7 дней. Проценты хранятся только на вашем компьютере в течение 8 дней.
- **Статус сервисов**: предупреждение на плитке, когда Claude, OpenAI или Cursor сообщают о сбое на своих публичных страницах статуса.
- **Настройки** в том же безрамочном окне: какой лимит определяет цвет и число на значке (5-часовой, недельный или меньший из них), какие окна показывать на карточке, цветовые пороги с предпросмотром, инструменты, интервал автообновления, автозапуск с Windows, горячая клавиша.
- **18 языков**, по умолчанию используется язык интерфейса Windows: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **Команда `limit`** для скриптов и агентов: `limit` выводит таблицу, `limit --json` выводит JSON. `limit --check 20` завершается с кодом 10, если лимит ниже 20% (добавьте `--tool claude`, чтобы проверить один инструмент).
- Один нативный исполняемый файл (Rust, egui). Без Python, без WebView и без установщика.

## Как считываются лимиты

LLM-BAR запрашивает данные об использовании через **штатную консольную утилиту** каждого инструмента в скрытой консоли (окно консоли никогда не появляется). Приложение **не обращается к моделям, не тратит токены и не читает ваши учётные данные** — аутентификацию выполняют сами CLI.

| Инструмент | Источник |
|---|---|
| Claude | `claude -p /usage` (хуки и MCP-серверы отключены на время запроса) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (один вызов, результат делится на две группы квот) |
| Grok Build (ранее Cursor) | `grok usage --json`, с откатом на `grok agent stdio` → `_x.ai/billing` |

Неустановленные инструменты отключены и заблокированы в Настройках. Единственные сетевые запросы, которые делает само приложение, — это запросы к публичным страницам статуса (`status.claude.com`, `status.openai.com`, `status.cursor.com`), и их можно отключить.

## Установка

Скачайте `LLM-BAR-<version>-windows-x64.zip` со страницы [Releases](https://github.com/cangumus0/LLM-BAR/releases), распакуйте в любую папку и запустите `ai-limit.exe`. При желании включите **Запускать с Windows** в Настройках. Исполняемые файлы пока не подписаны цифровой подписью, поэтому при первом запуске Windows SmartScreen может запросить подтверждение.

## Сборка

Требуется Rust (stable, тулчейн MSVC) под Windows.

```powershell
cargo build --release
```

В результате собираются `target\release\ai-limit.exe` (приложение для трея) и `target\release\limit.exe` (консольная утилита). Запустите `ai-limit.exe` и при желании включите **Запускать с Windows** в Настройках. Настройки хранятся в `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## Статус

Личный проект, только для Windows. Поддержка Grok Build основана на формате вывода CLI, задокументированном в CodexBar, и ещё не проверялась на реальном аккаунте. Все переводы, кроме турецкого, выполнены с помощью машинного перевода (Gemini); исправления приветствуются.

## Благодарности

LLM-BAR опирается на идеи следующих проектов:

- **[CodexBar](https://github.com/steipete/CodexBar)** от Peter Steinberger (MIT) — оригинальное приложение для строки меню macOS, держащее лимиты ИИ-инструментов перед глазами. Его документация по провайдерам (в частности, как Grok Build / Cursor и Grok CLI возвращают расход) помогла реализовать наши парсеры.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — порт CodexBar для Windows. Заимствованные идеи: индикатор темпа, глобальная горячая клавиша, проверка статуса провайдеров, следование языку интерфейса Windows и окно настроек с разделами.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — логотипы Claude и OpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — логотипы Gemini, Antigravity и Grok.
- Собрано с помощью [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) и [ureq](https://github.com/algesten/ureq).

Код из CodexBar и Win-CodexBar не копировался; лицензии встроенных ресурсов указаны в [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Названия продуктов и логотипы являются товарными знаками соответствующих правообладателей и используются только для обозначения сервисов.

## Лицензия

[MIT](../../LICENSE)
