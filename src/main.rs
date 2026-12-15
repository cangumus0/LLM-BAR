//! AI Limitleri: Claude, Codex ve Gemini'nin kalan kullanım limitini görev çubuğunda gösterir.
//!
//!     ai-limit.exe            simge + kart
//!     ai-limit.exe --kart     açılışta kartı göster
//!     ai-limit.exe --ayarlar  açılışta ayarları göster
//!     ai-limit.exe --gecmis   açılışta kullanım geçmişini göster
//! Komut satırı için ayrı konsol programı: limit.exe (src/cli.rs).
#![windows_subsystem = "windows"]

mod arayuz;
mod ayar;
mod dil;
mod gecmis;
mod grok;
mod logo;
mod okuyucu;
mod servis;
mod simge;
#[allow(dead_code)] // json_adi yalnız limit.exe içindir
mod veri;
mod win;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !win::tek_kopya("ai-limit-rs-tek-kopya") {
        return;
    }
    let baslangic = if args.iter().any(|a| a == "--ayarlar") {
        Some("ayarlar")
    } else if args.iter().any(|a| a == "--gecmis") {
        Some("gecmis")
    } else if args.iter().any(|a| a == "--kart") {
        Some("kart")
    } else {
        None
    };
    arayuz::calistir(baslangic);
}
