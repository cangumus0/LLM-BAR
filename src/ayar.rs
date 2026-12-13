//! Kullanıcı ayarları: %APPDATA%\AI Limitleri\ayar.json
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Oncelik {
    #[serde(rename = "5 saat")]
    BesSaat,
    #[serde(rename = "hafta")]
    Hafta,
    #[serde(rename = "en düşük")]
    EnDusuk,
}

/// Kartta hangi pencereler görünsün.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Goster {
    #[serde(rename = "ikisi")]
    Ikisi,
    #[serde(rename = "5 saat")]
    BesSaat,
    #[serde(rename = "hafta")]
    Hafta,
}

pub const ARALIKLAR: [u32; 5] = [1, 3, 5, 10, 15];
pub const VARSAYILAN_KISAYOL: &str = "Ctrl+Shift+U";

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ayar {
    pub oto: bool,
    pub aralik_dk: u32,
    pub oncelik: Oncelik,
    pub goster: Goster,
    pub ek_limitler: bool,
    pub claude: bool,
    pub codex: bool,
    pub gemini: bool,
    /// agy'deki Claude/GPT kotası
    pub agy_diger: bool,
    /// Grok Build (`grok` komut satırı aracıyla okunur)
    pub grok: bool,
    /// "sistem" ya da dil kodu (dil::DILLER)
    pub dil: String,
    /// Kartta tempo göstergesi
    pub tempo: bool,
    /// Sağlayıcı durum sayfalarını kontrol et
    pub servis: bool,
    /// Kartı açıp kapatan genel kısayol açık mı
    pub kisayol: bool,
    /// Kısayolun tuşları, ör. "Ctrl+Shift+U" (global-hotkey biçimi)
    pub kisayol_tus: String,
    /// Kalan bu değerin üstündeyse yeşil.
    pub yesil: u8,
    /// Kalan bu değerin üstündeyse sarı, değilse kırmızı.
    pub sari: u8,
}

impl Default for Ayar {
    fn default() -> Self {
        Ayar {
            oto: true,
            aralik_dk: 3,
            oncelik: Oncelik::BesSaat,
            goster: Goster::Ikisi,
            ek_limitler: true,
            claude: true,
            codex: true,
            gemini: true,
            agy_diger: true,
            grok: true,
            dil: "sistem".into(),
            tempo: true,
            servis: true,
            kisayol: true,
            kisayol_tus: VARSAYILAN_KISAYOL.into(),
            yesil: 50,
            sari: 20,
        }
    }
}

impl Ayar {
    pub fn dosya() -> PathBuf {
        let kok = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        kok.join("AI Limitleri").join("ayar.json")
    }

    pub fn yukle() -> Ayar {
        let mut a: Ayar = std::fs::read_to_string(Self::dosya())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .or_else(Self::eski_surumden)
            .unwrap_or_default();
        a.duzelt();
        a
    }

    /// İlk açılışta, programın yanındaki eski (Python sürümü) ayar.json'dan taşır.
    fn eski_surumden() -> Option<Ayar> {
        let yol = std::env::current_exe().ok()?.parent()?.join("ayar.json");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(yol).ok()?).ok()?;
        let mut a: Ayar = serde_json::from_value(v.clone()).ok()?;
        // eski biçimde araçlar bir liste: ["Claude", "Codex", "Gemini (agy)"]
        if let Some(liste) = v["araclar"].as_array() {
            let var = |ad: &str| liste.iter().any(|x| x.as_str() == Some(ad));
            a.claude = var("Claude");
            a.codex = var("Codex");
            a.gemini = var("Gemini (agy)");
        }
        a.duzelt();
        let _ = a.kaydet();
        Some(a)
    }

    /// Bozuk ya da elle değiştirilmiş değerleri geçerli aralığa çeker.
    pub fn duzelt(&mut self) {
        if !ARALIKLAR.contains(&self.aralik_dk) {
            self.aralik_dk = 3;
        }
        self.yesil = self.yesil.clamp(10, 95);
        self.sari = self.sari.clamp(5, self.yesil - 5);
        if self.kisayol_tus.parse::<global_hotkey::hotkey::HotKey>().is_err() {
            self.kisayol_tus = VARSAYILAN_KISAYOL.into();
        }
        if !crate::dil::DILLER.iter().any(|(k, _)| *k == self.dil) {
            self.dil = "sistem".into();
        }
        if !(self.claude || self.codex || self.gemini || self.agy_diger || self.grok) {
            self.claude = true;
            self.codex = true;
            self.gemini = true;
            self.agy_diger = true;
            self.grok = true;
        }
    }

    pub fn kaydet(&self) -> std::io::Result<()> {
        let yol = Self::dosya();
        if let Some(k) = yol.parent() {
            std::fs::create_dir_all(k)?;
        }
        std::fs::write(yol, serde_json::to_string_pretty(self).unwrap_or_default())
    }
}
