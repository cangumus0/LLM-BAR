# LLM-BAR

Süni intellekt kodlaşdırma alətlərinizin — Claude, Codex, Gemini (agy vasitəsilə), agy daxilindəki Claude/GPT kvotasının və Grok Build-in — istifadə limitlərindən nə qədər qaldığını saatın yanında, bir yerdə göstərən kiçik Windows trey tətbiqi.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="İstifadə zolaqları, sıfırlanma geri sayımları və templə LLM-BAR kartı" width="300"/>
  <img src="../settings-language.png" alt="Ayarlar, dil siyahısı" width="300"/>
</p>

## İmkanlar

- **Trey nişanı** ən aşağı qalıq faizi göstərir; öz təyin etdiyiniz hədlərə görə yaşıl / sarı / qırmızı rəng alır.
- **Kart** (sol klik və ya `Ctrl+Shift+U`): hər alət üçün 5 saatlıq və həftəlik pəncərələr, zolaqlar, sıfırlanma geri sayımları və modelə xas əlavə limitlərlə (məsələn, yuxarı Claude planlarında ayrıca həftəlik Fable limiti) bir blok.
- **Temp**: pəncərədə keçən vaxta görə gözlənilən istifadədən neçə faiz bəndi irəlidə və ya geridə olduğunuzu göstərir.
- **İstifadə tarixçəsi**: son 24 saat və ya 7 gün üçün qalan faizlərin qrafiki. Faizlər yalnız sizin kompüterinizdə, 8 gün saxlanılır.
- **Xidmət statusu**: Claude, OpenAI və ya Cursor ictimai status səhifələrində nasazlıq bildirdikdə blokda xəbərdarlıq görünür.
- **Ayarlar** eyni çərçivəsiz pəncərədə: nişanı hansı limitin idarə edəcəyi (5 saatlıq, həftəlik və ya hansı daha azdırsa), kartın hansı pəncərələri göstərəcəyi, ön baxışlı rəng hədləri, alətlər, avtomatik yeniləmə intervalı, Windows ilə başlatma, qısayol düyməsi.
- **18 dil**, susmaya görə Windows ekran dilini izləyir: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- Skriptlər və agentlər üçün **`limit` əmri**: `limit` cədvəl, `limit --json` isə JSON çıxarır. `limit --check 20` hər hansı limit 20%-dən aşağı olduqda 10 kodu ilə çıxır (tək aləti yoxlamaq üçün `--tool claude` əlavə edin).
- Tək nativ icra faylı (Rust, egui). Python, WebView və ya quraşdırıcı tələb olunmur.

## Limitlər necə oxunur

LLM-BAR istifadə məlumatını hər alətin **öz komanda sətri vasitəsindən** gizli konsolda sorğulayır (heç vaxt əlavə pəncərə açılmır). Tətbiq **heç bir modeli çağırmır, token xərcləmir və giriş məlumatlarınızı oxumur** — autentifikasiyanı CLI-lər özləri həll edir.

| Alət | Mənbə |
|---|---|
| Claude | `claude -p /usage` (sorğu üçün hook-lar və MCP serverləri söndürülür) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (bir çağırış, iki kvota qrupuna bölünür) |
| Grok Build (keçmiş Cursor) | `grok usage --json`, alınmadıqda `grok agent stdio` → `_x.ai/billing` |

Quraşdırılmamış alətlər Ayarlarda söndürülür və kilidlənir. Tətbiqin özünün etdiyi yeganə şəbəkə sorğuları ictimai status səhifələrinədir (`status.claude.com`, `status.openai.com`, `status.cursor.com`) və bunlar söndürülə bilər.

## Quraşdırma

[Releases](https://github.com/cangumus0/LLM-BAR/releases) səhifəsindən `LLM-BAR-<version>-windows-x64.zip` faylını yükləyin, istədiyiniz qovluğa çıxarın və `ai-limit.exe` faylını işə salın. İstəsəniz Ayarlarda **Windows ilə başlat** seçimini aktiv edin. İcra faylları hələ kod imzası ilə imzalanmadığından ilk işəsalmada Windows SmartScreen təsdiq istəyə bilər.

## Yığma

Windows-da Rust (stable, MSVC alət dəsti) tələb olunur.

```powershell
cargo build --release
```

Bu əmr `target\release\ai-limit.exe` (trey tətbiqi) və `target\release\limit.exe` (konsol aləti) fayllarını yaradır. `ai-limit.exe` faylını işə salın; istəsəniz Ayarlarda **Windows ilə başlat** seçimini aktiv edin. Ayarlar `%APPDATA%\AI Limitleri\ayar.json` ünvanında saxlanılır.

```powershell
cargo test
```

## Status

Şəxsi layihədir, yalnız Windows üçündür. Grok Build dəstəyi CodexBar tərəfindən sənədləşdirilən CLI çıxış formatına əsaslanır və hələ canlı hesabla sınaqdan keçirilməyib. Türkcədən başqa tərcümələr maşın tərcüməsi (Gemini) ilə hazırlanıb; düzəlişlər məmnuniyyətlə qəbul olunur.

## Təşəkkürlər

LLM-BAR bu layihələrin çiyinləri üzərində qurulub:

- Peter Steinberger tərəfindən **[CodexBar](https://github.com/steipete/CodexBar)** (MIT) — süni intellekt kodlaşdırma limitlərini göz önündə saxlayan orijinal macOS menyu çubuğu tətbiqi. Onun provayder sənədləşməsi (xüsusilə Grok Build / Cursor və Grok CLI-nin istifadəni necə göstərməsi) oxuyucularımız üçün istiqamət verdi.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — CodexBar-ın Windows portu. Buradan götürülən fikirlər: temp göstəricisi, qlobal qısayol düyməsi, provayder status yoxlamaları, Windows ekran dilini izləmə və bölməli ayarlar pəncərəsi.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude və OpenAI loqoları.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini, Antigravity və Grok loqoları.
- [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) və [ureq](https://github.com/algesten/ureq) ilə qurulub.

CodexBar və ya Win-CodexBar-dan heç bir kod kopyalanmayıb; daxil edilmiş resursların lisenziyaları üçün [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) faylına baxın. Məhsul adları və loqolar müvafiq sahiblərinin əmtəə nişanlarıdır və yalnız xidmətləri tanıtmaq məqsədilə istifadə olunur.

## Lisenziya

[MIT](../../LICENSE)
