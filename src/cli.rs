#![allow(dead_code)] // ortak modüllerin yalnız simge uygulamasında kullanılan kısımları
//! limit.exe: limitleri komut satırında gösterir (konsol programı; simge uygulamasıyla aynı okuyucular).
//!
//!     limit            tablo
//!     limit --json     ajanlar için JSON (eski Python sürümüyle aynı biçim)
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

fn komut_satiri(json_mu: bool) -> i32 {
    let mut a = ayar::Ayar::default();
    a.claude = true;
    a.codex = true;
    a.gemini = true;
    a.agy_diger = true;
    a.grok = true;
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
    let bos = limitler.is_empty();
    if json_mu {
        let v = json!({"zaman": d.zaman.format("%Y-%m-%dT%H:%M:%S%:z").to_string(), "limitler": limitler, "hatalar": hatalar});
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
    if bos { 1 } else { 0 }
}

fn main() {
    let json_mu = std::env::args().any(|a| a == "--json");
    std::process::exit(komut_satiri(json_mu));
}
