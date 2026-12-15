#![allow(dead_code)] // ortak modüllerin yalnız simge uygulamasında kullanılan kısımları
//! limit.exe: limitleri komut satırında gösterir (konsol programı; simge uygulamasıyla aynı okuyucular).
//!
//!     limit            tablo
//!     limit --json     ajanlar için JSON (eski Python sürümüyle aynı biçim)
//!     limit --check 20                 kalanı %20'nin altında limit varsa çıkış kodu 10
//!     limit --check 20 --tool claude   yalnız adı verilen araç(lar) (virgülle ayrılır)
//!
//! Çıkış kodları: 0 yeterli, 10 eşiğin altında, 1 okunamadı, 2 yanlış kullanım.
#[path = "ayar.rs"]
mod ayar;
#[path = "dil.rs"]
mod dil;
#[path = "grok.rs"]
mod grok;
#[path = "okuyucu.rs"]
mod okuyucu;
#[path = "win.rs"]
mod win;
#[path = "veri.rs"]
mod veri;

use serde_json::{json, Map, Value};
use veri::Arac;

#[derive(Default, Debug, PartialEq)]
struct Secenek {
    json: bool,
    esik: Option<u8>,
    araclar: Vec<Arac>,
}

fn arac_coz(s: &str) -> Option<Arac> {
    match s.trim().to_lowercase().as_str() {
        "claude" => Some(Arac::Claude),
        "codex" => Some(Arac::Codex),
        "gemini" => Some(Arac::Gemini),
        "claude/gpt" | "agy" => Some(Arac::AgyDiger),
        "grok" => Some(Arac::GrokBuild),
        _ => None,
    }
}

fn secenek_coz(args: &[String]) -> Result<Secenek, String> {
    let mut s = Secenek::default();
    let mut i = args.iter();
    while let Some(a) = i.next() {
        match a.as_str() {
            "--json" => s.json = true,
            "--taze" => {} // Python sürümünden kalma; bu sürüm hep taze okur
            "--check" => {
                let d = i.next().and_then(|d| d.trim_matches('%').parse::<u8>().ok()).filter(|d| (1..=100).contains(d));
                s.esik = Some(d.ok_or("--check 1 ile 100 arasında bir yüzde ister (ör. limit --check 20)")?);
            }
            "--tool" => {
                for ad in i.next().ok_or("--tool bir araç adı ister")?.split(',') {
                    s.araclar.push(arac_coz(ad).ok_or_else(|| format!("bilinmeyen araç: {ad} (claude, codex, gemini, agy, grok)"))?);
                }
            }
            _ => return Err(format!("bilinmeyen seçenek: {a}")),
        }
    }
    Ok(s)
}

/// Eşik denetiminin çıkış kodu ve eşiğin altındaki limitler. `istenen` boşsa okunabilen bütün araçlara bakar;
/// adı verilen araç okunamadıysa "yeterli" denmez, 1 döner.
fn denetle(d: &veri::Durum, esik: u8, istenen: &[Arac]) -> (i32, Vec<String>) {
    let mut dusuk = Vec::new();
    for (arac, s) in &d.araclar {
        for x in s.iter().flatten().filter(|x| x.kalan < esik) {
            dusuk.push(format!("{} {}: %{}", arac.json_adi(), x.json_adi(), x.kalan));
        }
    }
    let okundu = |a: &Arac| matches!(d.araclar.get(a), Some(Ok(_)));
    let eksik = if istenen.is_empty() { !d.araclar.keys().any(okundu) } else { !istenen.iter().all(okundu) };
    (if !dusuk.is_empty() { 10 } else if eksik { 1 } else { 0 }, dusuk)
}

fn komut_satiri(s: &Secenek) -> i32 {
    let json_mu = s.json;
    let mut a = ayar::Ayar::default();
    for x in Arac::HEPSI {
        x.sec(&mut a, s.araclar.is_empty() || s.araclar.contains(&x));
    }
    let d = okuyucu::oku(&a);
    let mut limitler = Map::new();
    let mut hatalar = Map::new();
    for (arac, s) in &d.araclar {
        match s {
            Ok(p) => {
                let satirlar: Vec<Value> = p
                    .iter()
                    .map(|x| {
                        json!({"pencere": x.json_adi(), "kullanilan": 100 - x.kalan, "kalan": x.kalan,
                               "sifirlanma": x.sifirlanma.map(|t| t.format("%Y-%m-%dT%H:%M%:z").to_string())})
                    })
                    .collect();
                limitler.insert(arac.json_adi().into(), satirlar.into());
            }
            Err(h) => {
                hatalar.insert(arac.json_adi().into(), h.clone().into());
            }
        }
    }
    for x in s.araclar.iter().filter(|x| !d.araclar.contains_key(x)) {
        hatalar.insert(x.json_adi().into(), "bu bilgisayarda bulunamadı".into());
        if !json_mu {
            eprintln!("{}: bu bilgisayarda bulunamadı", x.json_adi());
        }
    }
    let bos = limitler.is_empty();
    let denetim = s.esik.map(|e| denetle(&d, e, &s.araclar));
    if json_mu {
        let mut v = json!({"zaman": d.zaman.format("%Y-%m-%dT%H:%M:%S%:z").to_string(), "limitler": limitler, "hatalar": hatalar});
        if let Some((_, dusuk)) = &denetim {
            v["esik"] = s.esik.into();
            v["esik_altinda"] = json!(dusuk);
        }
        println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
    } else {
        println!("{:<18}{:<16}{:>6}  Sıfırlanma", "Araç", "Pencere", "Kalan");
        for (arac, s) in &d.araclar {
            match s {
                Ok(p) => {
                    for x in p {
                        let t = x.sifirlanma.map_or("-".into(), |t| t.format("%d.%m %H:%M").to_string());
                        println!("{:<18}{:<16}{:>6}  {}", arac.json_adi(), x.json_adi(), format!("%{}", x.kalan), t);
                    }
                }
                Err(h) => println!("{:<18}okunamadı: {}", arac.json_adi(), h),
            }
        }
    }
    match denetim {
        Some((kod, dusuk)) => {
            if !json_mu {
                for x in &dusuk {
                    println!("%{} altında: {x}", s.esik.unwrap_or(0));
                }
            }
            kod
        }
        None => bos as i32,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kod = match secenek_coz(&args) {
        Ok(s) => komut_satiri(&s),
        Err(h) => {
            eprintln!("{h}\nKullanım: limit [--json] [--check YÜZDE] [--tool claude,codex,gemini,agy,grok]");
            2
        }
    };
    std::process::exit(kod);
}

#[cfg(test)]
mod testler {
    use super::*;
    use veri::{Durum, Pencere, Tur};

    fn coz(s: &str) -> Result<Secenek, String> {
        secenek_coz(&s.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn secenekler() {
        assert_eq!(coz("").unwrap(), Secenek::default());
        assert_eq!(coz("--taze").unwrap(), Secenek::default());
        let s = coz("--check 20% --tool claude,codex --json").unwrap();
        assert_eq!(s, Secenek { json: true, esik: Some(20), araclar: vec![Arac::Claude, Arac::Codex] });
        for yanlis in ["--check", "--check 0", "--check 101", "--check x", "--tool", "--tool yok", "--chek 20"] {
            assert!(coz(yanlis).is_err(), "{yanlis}");
        }
    }

    #[test]
    fn esik_kodlari() {
        let p = |k: u8| Ok(vec![Pencere::yeni(Tur::BesSaat, None, (100 - k) as f64, None)]);
        let d = Durum { zaman: chrono::Local::now(), araclar: [(Arac::Claude, p(20)), (Arac::Codex, Err("x".into()))].into() };
        assert_eq!(denetle(&d, 20, &[]).0, 0); // tam eşikte: altında değil
        assert_eq!(denetle(&d, 21, &[]).0, 10);
        assert_eq!(denetle(&d, 20, &[Arac::Codex]).0, 1); // istenen araç okunamadı
        assert_eq!(denetle(&d, 20, &[Arac::GrokBuild]).0, 1);
        let bos = Durum { zaman: chrono::Local::now(), araclar: Default::default() };
        assert_eq!(denetle(&bos, 20, &[]).0, 1);
    }
}
