# LLM-BAR

Claude, Codex, Gemini(agy 경유), agy 내 Claude/GPT 할당량, Grok Build 등 AI 코딩 도구의 남은 사용량 한도를 시계 옆 한곳에서 보여주는 가벼운 Windows 트레이 앱입니다.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="사용량 바, 초기화 카운트다운, 페이스가 표시된 LLM-BAR 카드" width="300"/>
  <img src="../settings-language.png" alt="설정, 언어 목록" width="300"/>
</p>

## 기능

- **트레이 아이콘**: 가장 적게 남은 잔여 비율을 표시하며, 직접 정한 임계값에 따라 초록 / 노랑 / 빨강으로 표시합니다.
- **카드**(좌클릭 또는 `Ctrl+Shift+U`): 도구별 타일에 5시간 및 주간 구간, 사용량 바, 초기화 카운트다운, 모델별 추가 한도(예: 상위 Claude 플랜의 별도 Fable 주간 한도)를 표시합니다.
- **페이스**: 현재 구간의 경과 시간 대비 예상 사용량보다 몇 포인트 앞서거나 뒤처져 있는지 알려줍니다.
- **사용 기록**: 최근 24시간 또는 7일간의 남은 백분율 차트. 백분율은 내 컴퓨터에만 8일간 보관됩니다.
- **서비스 상태**: Claude, OpenAI 또는 Cursor의 공식 상태 페이지에 장애가 보고되면 해당 타일에 경고를 표시합니다.
- **설정**(같은 테두리 없는 창 안): 아이콘 기준 한도(5시간, 주간 또는 더 낮은 값), 카드에 표시할 구간, 미리보기가 포함된 색상 임계값, 도구 선택, 자동 새로고침 간격, Windows 시작 시 실행, 단축키.
- **18개 언어 지원**(기본적으로 Windows 표시 언어를 따름): Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **스크립트 및 에이전트용 `limit` 명령**: `limit`는 표 형식으로, `limit --json`은 JSON으로 출력합니다. `limit --check 20`은 한도가 20% 미만일 때 종료 코드 10으로 종료합니다(특정 도구만 확인하려면 `--tool claude` 추가).
- 단일 네이티브 실행 파일(Rust, egui). Python, WebView, 설치 프로그램이 필요 없습니다.

## 한도를 읽는 방식

LLM-BAR는 숨겨진 콘솔에서 각 도구의 **자체 명령줄 도구**에 사용량을 질의합니다(창이 절대 나타나지 않습니다). **모델을 호출하지 않고, 토큰을 소비하지 않으며, 자격 증명을 읽지 않습니다** — 인증은 각 CLI가 직접 처리합니다.

| 도구 | 출처 |
|---|---|
| Claude | `claude -p /usage` (조회 시 hooks 및 MCP 서버 비활성화) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (한 번의 호출로 두 할당량 그룹으로 분리) |
| Grok Build (구 Cursor) | `grok usage --json`, 실패 시 `grok agent stdio` → `_x.ai/billing`으로 폴백 |

설치되지 않은 도구는 설정에서 꺼진 상태로 잠깁니다. 앱 자체가 보내는 네트워크 요청은 공개 상태 페이지(`status.claude.com`, `status.openai.com`, `status.cursor.com`)뿐이며, 원하면 끌 수 있습니다.

## 설치

[Releases](https://github.com/cangumus0/LLM-BAR/releases)에서 `LLM-BAR-<version>-windows-x64.zip`을 내려받아 원하는 폴더에 압축을 풀고 `ai-limit.exe`를 실행하세요. 원한다면 설정에서 **Windows 시작 시 실행**을 켤 수 있습니다. 실행 파일은 아직 코드 서명이 되어 있지 않아 첫 실행 시 Windows SmartScreen 확인 창이 뜰 수 있습니다.

## 빌드

Windows에서 Rust(stable, MSVC 툴체인)가 필요합니다.

```powershell
cargo build --release
```

빌드하면 `target\release\ai-limit.exe`(트레이 앱)와 `target\release\limit.exe`(콘솔 도구)가 생성됩니다. `ai-limit.exe`를 실행하고 원하면 설정에서 **Windows 시작 시 실행**을 활성화하세요. 설정은 `%APPDATA%\AI Limitleri\ayar.json`에 저장됩니다.

```powershell
cargo test
```

## 현재 상태

개인 프로젝트이며 Windows 전용입니다. Grok Build 지원은 CodexBar에 문서화된 CLI 출력 형식을 따르며 실제 계정에서는 아직 테스트되지 않았습니다. 튀르키예어 외의 번역은 기계 번역(Gemini)으로 작성되었으며, 수정 제안을 환영합니다.

## 크레딧 및 감사

LLM-BAR는 다음 프로젝트들의 토대 위에서 만들어졌습니다:

- **[CodexBar](https://github.com/steipete/CodexBar)** by Peter Steinberger (MIT) — AI 코딩 한도를 한눈에 볼 수 있게 해주는 원조 macOS 메뉴 막대 앱. 이 프로젝트의 공급자 문서(특히 Grok Build / Cursor 및 Grok CLI의 사용량 보고 방식)가 리더 구현에 큰 길잡이가 되었습니다.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — CodexBar의 Windows 포팅 버전. 페이스 표시기, 전역 단축키, 공급자 상태 확인, Windows 표시 언어 연동, 구역별 설정 창 등의 아이디어를 참고했습니다.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude 및 OpenAI 로고.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini, Antigravity 및 Grok 로고.
- [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg), [ureq](https://github.com/algesten/ureq)로 제작되었습니다.

CodexBar나 Win-CodexBar의 코드는 복사하지 않았습니다. 포함된 에셋의 라이선스는 [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)를 참고하세요. 제품 이름과 로고는 각 소유자의 상표이며 각 서비스를 식별하는 용도로만 사용됩니다.

## 라이선스

[MIT](../../LICENSE)
