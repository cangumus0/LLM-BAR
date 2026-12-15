//! Kullanım geçmişi: okunan kalan yüzdeler %APPDATA%\AI Limitleri\gecmis.json içinde tutulur.
//! Yalnız yüzde ve zaman saklanır; dosya bu bilgisayardan çıkmaz, 8 günden eskisi silinir.
use crate::veri::{Arac, Durum, Pencere, Tur};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Bundan uzun süre okuma yoksa arası "bilinmiyor" sayılır (en uzun otomatik aralık 15 dakika).
pub const BOSLUK_SN: i64 = 20 * 60;
const SAKLA_SN: i64 = 8 * 24 * 3600;

/// Değerin aralıksız aynı okunduğu süre.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Kesit {
    pub bas: i64,
    pub son: i64,
    pub kalan: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Seri {
    arac: String,
    tur: String,
    ek: Option<String>,
    pub kesitler: Vec<Kesit>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Gecmis {
    seriler: Vec<Seri>,
}

fn tur_adi(t: Tur) -> &'static str {
    match t {
        Tur::BesSaat => "5saat",
        Tur::Hafta => "hafta",
        Tur::Ay => "ay",
        Tur::Diger => "diger",
    }
}

fn tur_coz(s: &str) -> Tur {
    match s {
        "5saat" => Tur::BesSaat,
        "hafta" => Tur::Hafta,
        "ay" => Tur::Ay,
        _ => Tur::Diger,
    }
}

impl Gecmis {
    fn dosya() -> PathBuf {
        crate::ayar::Ayar::dosya().with_file_name("gecmis.json")
    }

    /// Dosya yoksa ya da bozuksa boş geçmişle başlar.
    pub fn yukle() -> Gecmis {
        std::fs::read_to_string(Self::dosya()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    /// Önce geçici dosyaya yazar ki yarıda kalırsa eski geçmiş bozulmasın.
    pub fn kaydet(&self) -> std::io::Result<()> {
        let yol = Self::dosya();
        if let Some(k) = yol.parent() {
            std::fs::create_dir_all(k)?;
        }
        let gecici = yol.with_extension("json.yeni");
        std::fs::write(&gecici, serde_json::to_string(self)?)?;
        std::fs::rename(gecici, yol)
    }

    /// Başarıyla okunan değerleri ekler, eskileri atar.
    pub fn ekle(&mut self, d: &Durum) {
        let simdi = d.zaman.timestamp();
        for (arac, sonuc) in &d.araclar {
            for p in sonuc.iter().flatten() {
                let (a, t) = (arac.json_adi(), tur_adi(p.tur));
                let i = self.seriler.iter().position(|s| s.arac == a && s.tur == t && s.ek == p.ek).unwrap_or_else(|| {
                    self.seriler.push(Seri { arac: a.into(), tur: t.into(), ek: p.ek.clone(), kesitler: Vec::new() });
                    self.seriler.len() - 1
                });
                let k = &mut self.seriler[i].kesitler;
                // saat geri alındıysa ileride kalan kayıtlar atılır
                k.retain(|x| x.son <= simdi);
                match k.last_mut() {
                    Some(x) if x.kalan == p.kalan && simdi - x.son <= BOSLUK_SN => x.son = simdi,
                    _ => k.push(Kesit { bas: simdi, son: simdi, kalan: p.kalan }),
                }
            }
        }
        for s in &mut self.seriler {
            s.kesitler.retain(|x| x.son >= simdi - SAKLA_SN);
        }
        self.seriler.retain(|s| !s.kesitler.is_empty());
    }

    /// Aracın kayıtlı pencereleri (son bilinen değerle) ve kesitleri.
    pub fn arac(&self, arac: Arac) -> (Vec<Pencere>, Vec<&Seri>) {
        self.seriler
            .iter()
            .filter(|s| s.arac == arac.json_adi())
            .map(|s| {
                let kalan = s.kesitler.last().map_or(0, |k| k.kalan.min(100));
                (Pencere::yeni(tur_coz(&s.tur), s.ek.clone(), (100 - kalan) as f64, None), s)
            })
            .unzip()
    }
}

/// `an` anındaki değer; o sırada okuma yoksa None.
pub fn deger(k: &[Kesit], an: i64) -> Option<u8> {
    let i = k.iter().rposition(|x| x.bas <= an)?;
    let sonraki = k.get(i + 1).is_some_and(|s| s.bas - k[i].son <= BOSLUK_SN);
    (an <= k[i].son || sonraki).then_some(k[i].kalan)
}

#[cfg(test)]
mod testler {
    use super::*;
    use chrono::{Local, TimeZone};
    use std::collections::BTreeMap;

    fn durum(sn: i64, kalan: u8) -> Durum {
        let p = Pencere::yeni(Tur::BesSaat, None, (100 - kalan) as f64, None);
        Durum { zaman: Local.timestamp_opt(sn, 0).unwrap(), araclar: BTreeMap::from([(Arac::Claude, Ok(vec![p]))]) }
    }

    #[test]
    fn birlestirme_bosluk_ve_silme() {
        let t0 = 1_800_000_000;
        let mut g = Gecmis::default();
        for (dk, k) in [(0, 80), (3, 80), (6, 80), (9, 75), (120, 75)] {
            g.ekle(&durum(t0 + dk * 60, k));
        }
        let (p, s) = g.arac(Arac::Claude);
        assert_eq!((p.len(), p[0].kalan), (1, 75));
        let k = &s[0].kesitler;
        // aynı değerler birleşir; uzun aradan sonra aynı değer de yeni kesittir
        assert_eq!(k.len(), 3);
        assert_eq!(k[0], Kesit { bas: t0, son: t0 + 360, kalan: 80 });
        assert_eq!(deger(k, t0 + 60), Some(80));
        assert_eq!(deger(k, t0 + 7 * 60), Some(80));
        assert_eq!(deger(k, t0 + 60 * 60), None);
        assert_eq!(deger(k, t0 - 1), None);
        // yazılıp okunabilir
        let g2: Gecmis = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(&g2.arac(Arac::Claude).1[0].kesitler, k);
        // 8 günden eskiler silinir, okunamayan araç kayıt eklemez
        g.ekle(&durum(t0 + 9 * 86400, 60));
        assert_eq!(g.arac(Arac::Claude).1[0].kesitler.len(), 1);
        let bozuk = Durum { zaman: Local::now(), araclar: BTreeMap::from([(Arac::Codex, Err("x".into()))]) };
        g.ekle(&bozuk);
        assert!(g.arac(Arac::Codex).0.is_empty());
    }
}
