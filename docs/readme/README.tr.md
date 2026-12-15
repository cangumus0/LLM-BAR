# LLM-BAR

Yapay zekâ kodlama araçlarınızın kullanım limitlerinden ne kadar kaldığını — Claude, Codex, Gemini (agy üzerinden), agy içindeki Claude/GPT kotası ve Grok Build — saatin yanında, tek bir yerde gösteren küçük bir Windows sistem tepsisi uygulaması.

[English](../../README.md) · [English (UK)](README.en-GB.md) · [English (AU)](README.en-AU.md) · [Türkçe](README.tr.md) · [Español (España)](README.es-ES.md) · [Español (Latinoamérica)](README.es-419.md) · [Português (Brasil)](README.pt-BR.md) · [Português (Portugal)](README.pt-PT.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [Azərbaycanca](README.az.md) · [العربية](README.ar.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

<p>
  <img src="../card.png" alt="Kullanım çubukları, sıfırlama geri sayımları ve tempo göstergesiyle LLM-BAR kartı" width="300"/>
  <img src="../settings-language.png" alt="Ayarlar, dil listesi" width="300"/>
</p>

## Özellikler

- **Sistem tepsisi simgesi** kalan en düşük yüzdeyi gösterir; kendi eşik değerlerinize göre yeşil / sarı / kırmızı renk alır.
- **Kart** (sol tık veya `Ctrl+Shift+U`): her araç için 5 saatlik ve haftalık pencereleri, çubukları, sıfırlama geri sayımlarını ve modele özel ek limitleri (ör. üst Claude planlarında ayrı Fable haftalık limiti) gösteren birer kutucuk.
- **Tempo**: pencere içinde geçen süreye göre beklenen kullanımın kaç puan önünde veya gerisinde olduğunuzu gösterir.
- **Kullanım geçmişi**: son 24 saat veya 7 gün için kalan yüzdelerin grafiği. Yüzdeler yalnızca bilgisayarınızda, 8 gün saklanır.
- **Servis durumu**: Claude, OpenAI veya Cursor genel durum sayfalarında bir sorun bildirdiğinde kutucuk üzerinde uyarı gösterir.
- **Ayarlar** aynı çerçevesiz pencere içinde: simgeyi hangi limitin belirleyeceği (5 saatlik, haftalık veya hangisi daha düşükse), kartta hangi pencerelerin görüneceği, önizlemeli renk eşikleri, araçlar, otomatik yenileme aralığı, Windows ile başlatma, kısayol tuşu.
- **18 dil**, varsayılan olarak Windows görüntüleme dilini takip eder: Türkçe, English (US/UK/Australia), Español (España/Latinoamérica), Português (Brasil/Portugal), Deutsch, Français, Italiano, Русский, Azərbaycanca, العربية, 日本語, 한국어, 简体中文, 繁體中文.
- Betikler ve ajanlar için **`limit` komutu**: `limit` tablo yazdırır, `limit --json` JSON çıktısı verir. `limit --check 20` bir limit %20'nin altındaysa 10 koduyla çıkar (tek bir aracı kontrol etmek için `--tool claude` ekleyin).
- Tek bir yerel çalıştırılabilir dosya (Rust, egui). Python yok, WebView yok, kurulum gerekmez.

## Limitler nasıl okunur

LLM-BAR, her aracın **kendi komut satırı aracına** gizli bir konsolda kullanım bilgisini sorar (hiçbir pencere açılmaz). **Herhangi bir modeli çağırmaz, token harcamaz ve kimlik bilgilerinizi okumaz** — kimlik doğrulamayı CLI araçlarının kendisi halleder.

| Araç | Kaynak |
|---|---|
| Claude | `claude -p /usage` (sorgu sırasında hook'lar ve MCP sunucuları devre dışı bırakılır) |
| Codex | `codex app-server` → `account/rateLimits/read` |
| Gemini, Claude/GPT (agy) | `agy -p /usage` (tek çağrı, iki kota grubuna ayrılır) |
| Grok Build (eski adıyla Cursor) | `grok usage --json`, başarısız olursa `grok agent stdio` → `_x.ai/billing` |

Yüklü olmayan araçlar Ayarlar'da kapalı ve kilitlidir. Uygulamanın kendisinin yaptığı tek ağ istekleri genel durum sayfalarınadır (`status.claude.com`, `status.openai.com`, `status.cursor.com`) ve bunlar da kapatılabilir.

## Kurulum

[Releases](https://github.com/cangumus0/LLM-BAR/releases) sayfasından `LLM-BAR-<version>-windows-x64.zip` dosyasını indirin, istediğiniz bir yere çıkarın ve `ai-limit.exe` dosyasını çalıştırın. İsterseniz Ayarlar'dan **Windows ile başlat** seçeneğini açabilirsiniz. Çalıştırılabilir dosyalar henüz kod imzalı olmadığından ilk açılışta Windows SmartScreen onay isteyebilir.

## Derleme

Windows üzerinde Rust (stable, MSVC araç zinciri) gerektirir.

```powershell
cargo build --release
```

Bu işlem `target\release\ai-limit.exe` (tepsi uygulaması) ve `target\release\limit.exe` (konsol aracı) dosyalarını üretir. `ai-limit.exe` dosyasını çalıştırın; isterseniz Ayarlar'dan **Windows ile başlat** seçeneğini etkinleştirin. Ayarlar `%APPDATA%\AI Limitleri\ayar.json` konumunda saklanır.

```powershell
cargo test
```

## Durum

Kişisel proje, yalnızca Windows içindir. Grok Build desteği CodexBar tarafından belgelenen CLI çıktı biçimini izler ve henüz canlı bir hesapla test edilmemiştir. Türkçe dışındaki çeviriler makine çevirisidir (Gemini); düzeltmeler memnuniyetle karşılanır.

## Katkılar ve teşekkürler

LLM-BAR bu projelerin omuzları üzerinde yükselir:

- **[CodexBar](https://github.com/steipete/CodexBar)** — Peter Steinberger (MIT): yapay zekâ kodlama limitlerini görünür tutan özgün macOS menü çubuğu uygulaması. Sağlayıcı dokümantasyonu (özellikle Grok Build / Cursor ve Grok CLI'ın kullanımı nasıl raporladığı) okuyucularımıza yol gösterdi.
- **[Win-CodexBar](https://github.com/nesszer/Win-CodexBar)** (MIT) — CodexBar'ın Windows uyarlaması. Ondan alınan fikirler: tempo göstergesi, genel kısayol tuşu, sağlayıcı durum kontrolleri, Windows görüntüleme dilini takip etme ve bölümlere ayrılmış ayarlar penceresi.
- **[simple-icons](https://github.com/simple-icons/simple-icons)** (CC0) — Claude ve OpenAI logoları.
- **[Lobe Icons](https://github.com/lobehub/lobe-icons)** (MIT) — Gemini, Antigravity ve Grok logoları.
- [egui / eframe](https://github.com/emilk/egui), [tray-icon](https://github.com/tauri-apps/tray-icon), [global-hotkey](https://github.com/tauri-apps/global-hotkey), [resvg](https://github.com/linebender/resvg) ve [ureq](https://github.com/algesten/ureq) ile geliştirildi.

CodexBar veya Win-CodexBar'dan hiçbir kod kopyalanmamıştır; dahil edilen varlıkların lisansları için [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) dosyasına bakın. Ürün adları ve logoları ilgili sahiplerinin ticari markalarıdır ve yalnızca her bir servisi belirtmek için kullanılır.

## Lisans

[MIT](../../LICENSE)
