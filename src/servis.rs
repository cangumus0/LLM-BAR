//! Sağlayıcıların herkese açık durum sayfaları (statuspage /api/v2/status.json). Kimlik bilgisi gönderilmez.
use crate::veri::Arac;
use serde_json::Value;
use std::collections::BTreeMap;

fn adres(arac: Arac) -> Option<&'static str> {
    match arac {
        Arac::Claude => Some("https://status.claude.com/api/v2/status.json"),
        Arac::Codex => Some("https://status.openai.com/api/v2/status.json"),
        Arac::GrokBuild => Some("https://status.cursor.com/api/v2/status.json"),
        // Gemini/agy için JSON durum sayfası yok
        Arac::Gemini | Arac::AgyDiger => None,
    }
}

/// "none" dışındaki göstergede açıklamayı döner (ör. "Partial System Outage").
pub fn coz(v: &Value) -> Option<String> {
    let durum = &v["status"];
    match durum["indicator"].as_str() {
        Some("none") | None => None,
        Some(_) => Some(durum["description"].as_str().unwrap_or("Incident").to_string()),
    }
}

/// Seçili araçların sorunlarını okur; okunamayan sayfa sorun sayılmaz.
pub fn oku(araclar: &[Arac]) -> BTreeMap<Arac, String> {
    let ajan = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(10)))
        .build()
        .new_agent();
    let isler: Vec<_> = araclar
        .iter()
        .filter_map(|a| adres(*a).map(|u| (*a, u)))
        .map(|(a, u)| {
            let ajan = ajan.clone();
            (a, std::thread::spawn(move || -> Option<String> {
                let metin = ajan.get(u).call().ok()?.body_mut().read_to_string().ok()?;
                coz(&serde_json::from_str(&metin).ok()?)
            }))
        })
        .collect();
    isler.into_iter().filter_map(|(a, i)| i.join().ok().flatten().map(|s| (a, s))).collect()
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;

    #[test]
    fn gosterge() {
        assert_eq!(coz(&json!({"status": {"indicator": "none", "description": "All Systems Operational"}})), None);
        assert_eq!(
            coz(&json!({"status": {"indicator": "minor", "description": "Partial Outage"}})).as_deref(),
            Some("Partial Outage")
        );
    }
}
