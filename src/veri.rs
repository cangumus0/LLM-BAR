//! Okunan limitler ve onlardan türetilen değerler (öncelik, renk, görünen satırlar).
use crate::ayar::{Ayar, Goster, Oncelik};
use crate::dil::{t, tf};
use chrono::{DateTime, Local};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Arac {
    Claude,
    Codex,
    Gemini,
    /// agy'deki Claude ve GPT modellerinin ortak kotası
    AgyDiger,
    /// Grok Build (eski adıyla Cursor)
    GrokBuild,
}

impl Arac {
    pub const HEPSI: [Arac; 5] = [Arac::Claude, Arac::Codex, Arac::Gemini, Arac::AgyDiger, Arac::GrokBuild];

    pub fn ad(self) -> &'static str {
        match self {
            Arac::Claude => "Claude",
            Arac::Codex => "Codex",
            Arac::Gemini => "Gemini",
            Arac::AgyDiger => "Claude/GPT",
            Arac::GrokBuild => "Grok Build",
        }
    }

    /// Adın yanında küçük yazılan kaynak (agy üzerinden okunanlar).
    pub fn kaynak(self) -> Option<&'static str> {
        matches!(self, Arac::Gemini | Arac::AgyDiger).then_some("agy")
    }

    /// Eski Python sürümüyle uyumlu JSON adı.
    pub fn json_adi(self) -> &'static str {
        match self {
            Arac::Gemini => "Gemini (agy)",
            Arac::AgyDiger => "Claude/GPT (agy)",
            a => a.ad(),
        }
    }

    pub fn secili(self, a: &Ayar) -> bool {
        match self {
            Arac::Claude => a.claude,
            Arac::Codex => a.codex,
            Arac::Gemini => a.gemini,
            Arac::AgyDiger => a.agy_diger,
            Arac::GrokBuild => a.grok,
        }
    }

    pub fn sec(self, a: &mut Ayar, deger: bool) {
        match self {
            Arac::Claude => a.claude = deger,
            Arac::Codex => a.codex = deger,
            Arac::Gemini => a.gemini = deger,
            Arac::AgyDiger => a.agy_diger = deger,
            Arac::GrokBuild => a.grok = deger,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tur {
    BesSaat,
    Hafta,
    /// Aylık fatura döngüsü (Grok Build)
    Ay,
    Diger,
}

#[derive(Clone, Debug)]
pub struct Pencere {
    pub tur: Tur,
    /// Modele özel limitin adı (ör. "Fable"); ana limitlerde None.
    pub ek: Option<String>,
    pub kalan: u8,
    pub sifirlanma: Option<DateTime<Local>>,
    /// Pencerenin toplam uzunluğu (dakika); tempo hesabı için.
    pub uzunluk_dk: Option<u32>,
}

impl Pencere {
    pub fn yeni(tur: Tur, ek: Option<String>, kullanilan: f64, sifirlanma: Option<DateTime<Local>>) -> Self {
        let k = kullanilan.round().clamp(0.0, 100.0) as u8;
        let uzunluk_dk = match tur {
            Tur::BesSaat => Some(300),
            Tur::Hafta => Some(10080),
            _ => None,
        };
        Pencere { tur, ek, kalan: 100 - k, sifirlanma, uzunluk_dk }
    }

    pub fn uzunluk(mut self, dk: Option<u32>) -> Self {
        if dk.is_some() {
            self.uzunluk_dk = dk;
        }
        self
    }

    /// Kullanım, pencerede geçen süreye göre beklenenden kaç puan ileride (+) ya da geride (−).
    pub fn tempo(&self) -> Option<i32> {
        let (t, dk) = (self.sifirlanma?, self.uzunluk_dk? as f64);
        if dk <= 0.0 {
            return None; // uzunluğu bilinmeyen/sıfır pencerede tempo anlamsız (sıfıra bölme)
        }
        let kalan_dk = (t - Local::now()).num_seconds() as f64 / 60.0;
        let gecen = (1.0 - kalan_dk / dk).clamp(0.0, 1.0);
        if gecen < 0.05 {
            return None; // pencerenin başında anlamlı değil
        }
        Some(((100 - self.kalan) as f64 - gecen * 100.0).round() as i32)
    }

    pub fn etiket(&self) -> String {
        let temel = match self.tur {
            Tur::BesSaat => crate::dil::ham("pencere.5saat"),
            Tur::Hafta => crate::dil::ham("pencere.hafta"),
            Tur::Ay => crate::dil::ham("pencere.ay"),
            Tur::Diger => crate::dil::ham("pencere.limit"),
        };
        // ham çeviri + Latin ek ad bir kez şekillendirilir (Arapçada Latin parça ters dönmesin)
        match &self.ek {
            Some(e) => crate::dil::sekillendir(&format!("{temel} · {e}")),
            None => crate::dil::sekillendir(&temel),
        }
    }

    /// Eski JSON biçimindeki pencere adı.
    pub fn json_adi(&self) -> String {
        let temel = match self.tur {
            Tur::BesSaat => "5 saat",
            Tur::Hafta => "hafta",
            Tur::Ay => "ay",
            Tur::Diger => "limit",
        };
        match &self.ek {
            Some(e) => format!("{temel} ({e})"),
            None => temel.to_string(),
        }
    }
}

pub type Sonuc = Result<Vec<Pencere>, String>;

#[derive(Clone, Debug)]
pub struct Durum {
    pub zaman: DateTime<Local>,
    pub araclar: BTreeMap<Arac, Sonuc>,
}

fn ana(p: &[Pencere], tur: Tur) -> Option<u8> {
    p.iter().find(|x| x.tur == tur && x.ek.is_none()).map(|x| x.kalan)
}

/// Ayardaki önceliğe göre aracın esas alınan kalan yüzdesi (yalnız ana limitler).
/// Seçilen pencere yoksa diğerine düşer.
pub fn oncelikli(p: &[Pencere], a: &Ayar) -> Option<u8> {
    let (b, h) = (ana(p, Tur::BesSaat), ana(p, Tur::Hafta));
    let sonuc = match a.oncelik {
        Oncelik::BesSaat => b.or(h),
        Oncelik::Hafta => h.or(b),
        Oncelik::EnDusuk => match (b, h) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        },
    };
    // 5 saatlik ve haftalık yoksa (ör. aylık fatura döngüsü) ilk ana limit
    sonuc.or_else(|| p.iter().find(|x| x.ek.is_none()).map(|x| x.kalan))
}

/// Kartta gösterilecek satırlar: önce öncelikli pencere, sonra diğeri, en sonda modele özel olanlar.
pub fn gorunen<'a>(p: &'a [Pencere], a: &Ayar) -> Vec<&'a Pencere> {
    let mut v: Vec<&Pencere> = p
        .iter()
        .filter(|x| a.ek_limitler || x.ek.is_none())
        .filter(|x| match a.goster {
            Goster::Ikisi => true,
            Goster::BesSaat => x.tur != Tur::Hafta,
            Goster::Hafta => x.tur != Tur::BesSaat,
        })
        .collect();
    let ilk = if a.oncelik == Oncelik::Hafta { Tur::Hafta } else { Tur::BesSaat };
    v.sort_by_key(|x| {
        let tur = if x.tur == ilk { 0 } else if x.tur == Tur::Diger { 2 } else { 1 };
        (x.ek.is_some() as u8, tur)
    });
    v
}

pub fn renk_rgb(kalan: Option<u8>, a: &Ayar) -> [u8; 3] {
    match kalan {
        None => [120, 120, 120],
        Some(k) if k > a.yesil => [46, 160, 67],
        Some(k) if k > a.sari => [210, 153, 34],
        Some(_) => [207, 34, 46],
    }
}

/// Simgedeki sayı: seçili araçların öncelikli kalanlarının en düşüğü.
pub fn en_dusuk(d: &Durum, a: &Ayar) -> Option<u8> {
    d.araclar
        .iter()
        .filter(|(arac, _)| arac.secili(a))
        .filter_map(|(_, s)| s.as_ref().ok().and_then(|p| oncelikli(p, a)))
        .min()
}

pub fn ipucu(d: &Durum, a: &Ayar) -> String {
    let mut s = t("ipucu.baslik");
    for (arac, sonuc) in d.araclar.iter().filter(|(x, _)| x.secili(a)) {
        match sonuc {
            Ok(p) => {
                let f = |t| ana(p, t).map_or("?".to_string(), |k| k.to_string());
                if ana(p, Tur::BesSaat).is_none() && ana(p, Tur::Hafta).is_none() {
                    // aylık döngü gibi 5 saat/hafta olmayan araçta tek değer (ör. Grok Build 75)
                    let k = oncelikli(p, a).map_or("?".to_string(), |k| k.to_string());
                    s += &format!("\n{} {k}", arac.ad());
                } else {
                    s += &format!("\n{} {}/{}", arac.ad(), f(Tur::BesSaat), f(Tur::Hafta));
                }
            }
            Err(_) => s += &format!("\n{} {}", arac.ad(), t("ipucu.okunamadi")),
        }
    }
    s.chars().take(127).collect()
}

pub fn sure_metni(zaman: Option<DateTime<Local>>) -> String {
    let Some(an) = zaman else { return String::new() };
    let sn = (an - Local::now()).num_seconds();
    if sn <= 0 {
        return t("sure.simdi");
    }
    let dk = sn / 60;
    match dk {
        0 => t("sure.az"),
        1..=59 => tf("sure.dk", &[("dk", &dk.to_string())]),
        60..=1439 => {
            let (sa, k) = (dk / 60, dk % 60);
            if k == 0 {
                tf("sure.sa", &[("sa", &sa.to_string())])
            } else {
                tf("sure.sa_dk", &[("sa", &sa.to_string()), ("dk", &k.to_string())])
            }
        }
        _ => an.format("%d.%m %H:%M").to_string(),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn p(tur: Tur, ek: Option<&str>, kalan: u8) -> Pencere {
        Pencere { tur, ek: ek.map(String::from), kalan, sifirlanma: None, uzunluk_dk: None }
    }

    #[test]
    fn gorunen_ve_oncelik() {
        let v = vec![p(Tur::BesSaat, None, 70), p(Tur::Hafta, None, 30), p(Tur::Hafta, Some("Fable"), 10)];
        let mut a = Ayar::default();
        let etiket = |a: &Ayar| gorunen(&v, a).iter().map(|x| x.etiket()).collect::<Vec<_>>();
        assert_eq!(etiket(&a), ["5 saat", "Hafta", "Hafta · Fable"]);
        assert_eq!(oncelikli(&v, &a), Some(70));
        a.oncelik = Oncelik::Hafta;
        assert_eq!(etiket(&a), ["Hafta", "5 saat", "Hafta · Fable"]);
        assert_eq!(oncelikli(&v, &a), Some(30)); // modele özel limit simgeyi etkilemez
        a.oncelik = Oncelik::EnDusuk;
        assert_eq!(oncelikli(&v, &a), Some(30));
        a.goster = Goster::BesSaat;
        assert_eq!(etiket(&a), ["5 saat"]);
        a.goster = Goster::Hafta;
        a.ek_limitler = false;
        assert_eq!(etiket(&a), ["Hafta"]);
        assert_eq!(renk_rgb(Some(51), &a), [46, 160, 67]);
        assert_eq!(renk_rgb(Some(50), &a), [210, 153, 34]);
        assert_eq!(renk_rgb(Some(20), &a), [207, 34, 46]);
    }

    #[test]
    fn ipucu_aylik_tek_deger() {
        let mut araclar = std::collections::BTreeMap::new();
        araclar.insert(Arac::GrokBuild, Ok(vec![p(Tur::Ay, None, 75)]));
        araclar.insert(Arac::Claude, Ok(vec![p(Tur::BesSaat, None, 40), p(Tur::Hafta, None, 60)]));
        let d = Durum { zaman: Local::now(), araclar };
        let s = ipucu(&d, &Ayar::default());
        assert!(s.contains("Grok Build 75"), "{s}");
        assert!(s.contains("Claude 40/60"), "{s}");
    }
}
