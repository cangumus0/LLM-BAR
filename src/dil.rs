//! Arayüz dili. Kaynak Türkçe (assets/dil/tr.json); diğer diller aynı anahtarlarla gömülü JSON.
//! Eksik anahtar Türkçeye, o da yoksa anahtarın kendisine düşer.
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

/// (kod, kendi dilindeki adı)
pub const DILLER: &[(&str, &str)] = &[
    ("tr", "Türkçe"),
    ("en-US", "English (US)"),
    ("en-GB", "English (UK)"),
    ("en-AU", "English (Australia)"),
    ("es-ES", "Español (España)"),
    ("es-419", "Español (Latinoamérica)"),
    ("pt-BR", "Português (Brasil)"),
    ("pt-PT", "Português (Portugal)"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("ru", "Русский"),
    ("az", "Azərbaycanca"),
    ("ar", "العربية"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh-Hans", "简体中文"),
    ("zh-Hant", "繁體中文"),
];

fn kaynak(kod: &str) -> &'static str {
    match kod {
        "en-US" => include_str!("../assets/dil/en-US.json"),
        "en-GB" => include_str!("../assets/dil/en-GB.json"),
        "en-AU" => include_str!("../assets/dil/en-AU.json"),
        "es-ES" => include_str!("../assets/dil/es-ES.json"),
        "es-419" => include_str!("../assets/dil/es-419.json"),
        "pt-BR" => include_str!("../assets/dil/pt-BR.json"),
        "pt-PT" => include_str!("../assets/dil/pt-PT.json"),
        "de" => include_str!("../assets/dil/de.json"),
        "fr" => include_str!("../assets/dil/fr.json"),
        "it" => include_str!("../assets/dil/it.json"),
        "ru" => include_str!("../assets/dil/ru.json"),
        "az" => include_str!("../assets/dil/az.json"),
        "ar" => include_str!("../assets/dil/ar.json"),
        "ja" => include_str!("../assets/dil/ja.json"),
        "ko" => include_str!("../assets/dil/ko.json"),
        "zh-Hans" => include_str!("../assets/dil/zh-Hans.json"),
        "zh-Hant" => include_str!("../assets/dil/zh-Hant.json"),
        _ => include_str!("../assets/dil/tr.json"),
    }
}

fn coz(kod: &str) -> HashMap<String, String> {
    serde_json::from_str(kaynak(kod)).unwrap_or_default()
}

static TURKCE: LazyLock<HashMap<String, String>> = LazyLock::new(|| coz("tr"));
static ETKIN: LazyLock<RwLock<(String, HashMap<String, String>)>> =
    LazyLock::new(|| RwLock::new(("tr".into(), HashMap::new())));

/// Windows görüntüleme dilinden desteklenen en yakın dil.
pub fn sistem_dili() -> &'static str {
    let mut tampon = [0u16; 85];
    let n = unsafe { windows_sys::Win32::Globalization::GetUserDefaultLocaleName(tampon.as_mut_ptr(), tampon.len() as i32) };
    let yerel = if n > 1 { String::from_utf16_lossy(&tampon[..(n - 1) as usize]) } else { String::new() };
    eslestir(&yerel)
}

/// "en-GB", "zh-TW", "es-MX" gibi bir yerel adını desteklenen dile eşler.
pub fn eslestir(yerel: &str) -> &'static str {
    let y = yerel.to_ascii_lowercase();
    let (dil, bolge) = y.split_once('-').unwrap_or((&y, ""));
    match dil {
        "tr" => "tr",
        "en" => match bolge {
            "gb" | "ie" | "nz" => "en-GB",
            "au" => "en-AU",
            _ => "en-US",
        },
        "es" => if bolge == "es" { "es-ES" } else { "es-419" },
        "pt" => if bolge == "pt" { "pt-PT" } else { "pt-BR" },
        "zh" => if bolge.contains("hant") || ["tw", "hk", "mo"].iter().any(|b| bolge.ends_with(b)) { "zh-Hant" } else { "zh-Hans" },
        "de" => "de",
        "fr" => "fr",
        "it" => "it",
        "ru" => "ru",
        "az" => "az",
        "ar" => "ar",
        "ja" => "ja",
        "ko" => "ko",
        _ => "en-US",
    }
}

/// Ayardaki değer ("sistem" ya da dil kodu) ile etkin dili değiştirir.
pub fn sec(ayar: &str) {
    let kod = if ayar == "sistem" { sistem_dili() } else { DILLER.iter().find(|(k, _)| *k == ayar).map_or("tr", |(k, _)| k) };
    let mut e = ETKIN.write().unwrap();
    if e.0 != kod || e.1.is_empty() {
        *e = (kod.to_string(), if kod == "tr" { TURKCE.clone() } else { coz(kod) });
    }
}

pub fn etkin() -> String {
    ETKIN.read().unwrap().0.clone()
}

fn arapca(c: char) -> bool {
    ('\u{0600}'..='\u{06FF}').contains(&c) || ('\u{0750}'..='\u{077F}').contains(&c) || ('\u{FB50}'..='\u{FEFF}').contains(&c)
}

/// Soldan sağa yazılan parça (Latin harf, rakam).
fn ltr(c: char) -> bool {
    c.is_ascii_alphanumeric() || (c.is_alphabetic() && !arapca(c) && (c as u32) < 0x0600)
}

/// Sağdan sola metin için ön işlem. egui 0.38 Arapça harfleri harfrust ile kendisi birleştirip parçayı
/// sağdan sola çiziyor ama satır içi yön ayrımı (bidi) yapmıyor: Arapça metnin içindeki Latin kelime ve
/// rakamlar da ters dönüyor ("Fable" → "elbaF"). Bu yüzden yalnızca o parçalar önceden ters çevrilir.
pub fn sekillendir(s: &str) -> String {
    if !s.chars().any(arapca) {
        return s.to_string();
    }
    let k: Vec<char> = s.chars().collect();
    let mut cikti = String::with_capacity(s.len());
    let mut i = 0;
    while i < k.len() {
        if !ltr(k[i]) {
            cikti.push(k[i]);
            i += 1;
            continue;
        }
        // soldan sağa parça: LTR karakterle başlar, araya giren boşluk/işaretler son LTR karaktere kadar dahil
        let mut son = i;
        let mut j = i;
        while j < k.len() && !arapca(k[j]) {
            if ltr(k[j]) {
                son = j;
            }
            j += 1;
        }
        // rakama bitişik yüzde işareti parçaya dahil
        if son + 1 < k.len() && k[son + 1] == '%' && k[son].is_ascii_digit() {
            son += 1;
        }
        if i > 0 && k[i - 1] == '%' && k[i].is_ascii_digit() && cikti.ends_with('%') {
            cikti.pop();
            i -= 1;
        }
        cikti.extend(k[i..=son].iter().rev());
        i = son + 1;
    }
    cikti
}

/// Şekillendirilmemiş çeviri; sonuna başka metin eklenip tümü bir kez `sekillendir`den geçirilecekse.
pub fn ham(anahtar: &str) -> String {
    let e = ETKIN.read().unwrap();
    e.1.get(anahtar).or_else(|| TURKCE.get(anahtar)).cloned().unwrap_or_else(|| anahtar.to_string())
}

pub fn t(anahtar: &str) -> String {
    let e = ETKIN.read().unwrap();
    let ham = e.1.get(anahtar).or_else(|| TURKCE.get(anahtar)).cloned().unwrap_or_else(|| anahtar.to_string());
    sekillendir(&ham)
}

/// Yer tutuculu metin: tf("alt.son", &[("saat", "12:30")]).
pub fn tf(anahtar: &str, degerler: &[(&str, &str)]) -> String {
    let e = ETKIN.read().unwrap();
    let mut s = e.1.get(anahtar).or_else(|| TURKCE.get(anahtar)).cloned().unwrap_or_else(|| anahtar.to_string());
    drop(e);
    for (ad, deger) in degerler {
        s = s.replace(&format!("{{{ad}}}"), deger);
    }
    sekillendir(&s)
}

/// Yerel yüzde yazımı: Türkçe "%50", İngilizce "50%".
pub fn yuzde(n: u8) -> String {
    tf("yuzde", &[("n", &n.to_string())])
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yerel_eslestirme() {
        assert_eq!(eslestir("en-GB"), "en-GB");
        assert_eq!(eslestir("en-US"), "en-US");
        assert_eq!(eslestir("es-MX"), "es-419");
        assert_eq!(eslestir("zh-TW"), "zh-Hant");
        assert_eq!(eslestir("zh-Hant-HK"), "zh-Hant");
        assert_eq!(eslestir("zh-CN"), "zh-Hans");
        assert_eq!(eslestir("pt-PT"), "pt-PT");
        assert_eq!(eslestir("tr-TR"), "tr");
        assert_eq!(eslestir("nl-NL"), "en-US");
    }

    #[test]
    fn arapca_icindeki_latin_parcalar() {
        assert_eq!(sekillendir("Claude 50%"), "Claude 50%");
        assert_eq!(sekillendir("مثل Fable الأسبوعي"), "مثل elbaF الأسبوعي");
        assert_eq!(sekillendir("أعلى من 50% ·"), "أعلى من %05 ·");
        assert_eq!(sekillendir("يُقرأ عبر grok login أولاً"), "يُقرأ عبر nigol korg أولاً");
        assert_eq!(sekillendir("العربية"), "العربية");
    }

    #[test]
    fn butun_diller_butun_anahtarlar() {
        let tr = coz("tr");
        for (kod, _) in DILLER.iter().filter(|(k, _)| *k != "tr") {
            let d = coz(kod);
            if d.is_empty() {
                continue; // henüz çevrilmemiş dil Türkçeye düşer
            }
            for (k, v) in &tr {
                let c = d.get(k).unwrap_or_else(|| panic!("{kod}: {k} eksik"));
                // yer tutucular aynı kalmalı
                for p in v.split('{').skip(1).filter_map(|x| x.split_once('}')).map(|(a, _)| a) {
                    assert!(c.contains(&format!("{{{p}}}")), "{kod}: {k} içinde {{{p}}} yok: {c}");
                }
            }
        }
    }

}
