# LLM-BAR

تطبيق صغير في شريط النظام لنظام Windows يعرض المتبقي من حدود استخدام أدوات البرمجة بالذكاء الاصطناعي لديك — Claude وCodex وGemini (عبر agy) وحصة Claude/GPT في agy وGrok Build — في مكان واحد بجانب الساعة.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="بطاقة LLM-BAR مع أشرطة الاستخدام والعد التنازلي لإعادة التعيين والوتيرة" width="300"/>
  <img src="../settings-language.png" alt="الإعدادات، قائمة اللغات" width="300"/>
</p>

## الميزات

- **أيقونة شريط النظام** تعرض أدنى نسبة مئوية متبقية؛ بالأخضر / الأصفر / الأحمر وفق العتبات التي تحددها.
- **البطاقة** (نقرة يسرى أو `Ctrl+Shift+U`): مربع لكل أداة يعرض نافذتَي الـ 5 ساعات والأسبوع، وأشرطة الاستخدام، والعد التنازلي لإعادة التعيين، والحدود الإضافية الخاصة بالنماذج (مثل حد Fable الأسبوعي المنفصل في خطط Claude الأعلى).
- **الوتيرة**: بكم نقطة تتقدم أو تتأخر عن الاستهلاك المتوقع مقارنةً بالوقت المنقضي من النافذة.
- **سجل الاستخدام**: رسم بياني للنسب المئوية المتبقية خلال آخر 24 ساعة أو 7 أيام. تُحفظ النسب على جهازك فقط لمدة 8 أيام.
- **حالة الخدمة**: تحذير على المربع عندما تبلغ Claude أو OpenAI أو Cursor عن عطل في صفحات الحالة العامة الخاصة بها.
- **الإعدادات** في النافذة نفسها دون إطار: الحد الذي يتحكم بالأيقونة (5 ساعات، أسبوعي، أو أيهما أقل)، والنوافذ التي تعرضها البطاقة، وعتبات الألوان مع معاينة، والأدوات، وفاصل التحديث التلقائي، والتشغيل مع Windows، واختصار لوحة المفاتيح.
- **18 لغة**، تتبع لغة عرض Windows افتراضيًا: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- **أمر `limit`** للسكربتات والوكلاء: يطبع `limit` جدولًا، ويطبع `limit --json` مخرجات JSON. ينهي الأمر `limit --check 20` التنفيذ بالرمز 10 عندما يكون أي حد أقل من 20% (أضف `--tool claude` لفحص أداة واحدة).
- ملف تنفيذي أصلي واحد (Rust، egui). لا حاجة إلى Python ولا WebView ولا مثبّت.

## كيف تُقرأ الحدود

يستعلم LLM-BAR من **أداة سطر الأوامر الخاصة بكل أداة** عن استخدامها داخل وحدة تحكم مخفية (لا تظهر أي نافذة إطلاقًا). وهو **لا يستدعي أي نموذج، ولا يستهلك رموزًا (tokens)، ولا يقرأ بيانات اعتمادك** — فواجهات سطر الأوامر تتولى المصادقة بنفسها.

| الأداة | المصدر |
|---|---|
| Claude | `claude -p /usage` (مع تعطيل الـ hooks وخوادم MCP أثناء الاستعلام) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini وClaude/GPT (agy) | `agy -p /usage` (استدعاء واحد يُقسَّم إلى مجموعتَي الحصص) |
| Grok Build (سابقًا Cursor) | `grok usage --json`، مع الرجوع الاحتياطي إلى `grok agent stdio` → `_x.ai/billing` |

الأدوات غير المثبّتة تكون معطّلة ومقفلة في الإعدادات. طلبات الشبكة الوحيدة التي يجريها التطبيق نفسه هي إلى صفحات الحالة العامة (`status.claude.com` و`status.openai.com` و`status.cursor.com`)، ويمكن إيقافها.

## التثبيت

نزّل `LLM-BAR-<version>-windows-x64.zip` من صفحة [الإصدارات](https://github.com/cangumus0/LLM-BAR/releases)، وفك ضغطه في أي مكان ثم شغّل `ai-limit.exe`. فعّل خيار **التشغيل مع Windows** في الإعدادات إذا أردت. الملفات التنفيذية ليست موقّعة رقميًا بعد، لذا قد يطلب Windows SmartScreen تأكيدك عند التشغيل الأول.

## البناء

يتطلب Rust (الإصدار المستقر، سلسلة أدوات MSVC) على Windows.

```powershell
cargo build --release
```

ينتج عن ذلك `target\release\ai-limit.exe` (تطبيق شريط النظام) و`target\release\limit.exe` (أداة سطر الأوامر). شغّل `ai-limit.exe`؛ وفعّل **التشغيل مع Windows** في الإعدادات إذا رغبت. تُحفظ الإعدادات في `%APPDATA%\AI Limitleri\ayar.json`.

```powershell
cargo test
```

## الحالة

مشروع شخصي، لنظام Windows فقط. يتبع دعم Grok Build تنسيق مخرجات سطر الأوامر الموثّق في CodexBar ولم يُختبر بعد مع حساب فعلي. الترجمات غير التركية مترجمة آليًا (عبر Gemini)؛ ونرحب بالتصحيحات.

## الشكر والتقدير

يقوم LLM-BAR على أكتاف هذه المشاريع:

- **[CodexBar](https://github.com/steipete/CodexBar)** من تطوير Peter Steinberger (MIT) — تطبيق شريط القوائم الأصلي لنظام macOS الذي يبقي حدود البرمجة بالذكاء الاصطناعي ظاهرة أمامك. وقد استرشدنا بتوثيق المزوّدين فيه (وخاصة طريقة إبلاغ Grok Build / Cursor وGrok CLI عن الاستخدام) لبناء وحدات القراءة لدينا.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — نسخة Windows من CodexBar. الأفكار المستلهمة منه: مؤشر الوتيرة، واختصار لوحة المفاتيح العام، وفحص حالة المزوّدين، واتباع لغة عرض Windows، ونافذة الإعدادات المقسّمة.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — شعارا Claude وOpenAI.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — شعارات Gemini وAntigravity وGrok.
- مبني باستخدام [egui / eframe](https://github.com/emilk/egui) و[tray-icon](https://github.com/tauri-apps/tray-icon) و[global-hotkey](https://github.com/tauri-apps/global-hotkey) و[resvg](https://github.com/linebender/resvg) و[ureq](https://github.com/algesten/ureq).

لم يُنسخ أي كود من CodexBar أو Win-CodexBar؛ راجع [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) للاطلاع على تراخيص الأصول المضمّنة. أسماء المنتجات والشعارات هي علامات تجارية مملوكة لأصحابها، وتُستخدم فقط للتعريف بكل خدمة.

## الترخيص

[MIT](../../LICENSE)
