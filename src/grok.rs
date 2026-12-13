//! Grok Build limitleri, diğer araçlar gibi kendi komut satırı aracıyla (`grok`) okunur.
//! Oturum anahtarına ya da tarayıcı çerezlerine dokunulmaz; kimlik doğrulamayı CLI'ın kendisi yapar.
//!
//! Sıra (CodexBar belgelerindeki "Grok CLI" kipi, docs/grok.md):
//! 1. `grok usage --json` → {"status":"ok","usedPercent":n,"period":"weekly","resetsAt":"…","partialFailure":null}
//! 2. olmazsa `grok agent stdio` üzerinden JSON-RPC `initialize` + `_x.ai/billing`
use crate::dil::{t, tf};
use crate::okuyucu::{agaci_kapat, baslat, bul, calistir_json, ev, komut, ortam, satir_okuyucu};
use crate::veri::{Pencere, Sonuc, Tur};
use chrono::{DateTime, Local};
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};

pub fn yol() -> Option<PathBuf> {
    bul(
        &["grok.exe", "grok.cmd"],
        &[ev().join(".grok/bin/grok.exe"), ortam("LOCALAPPDATA").join("Programs/grok/grok.exe"), ortam("APPDATA").join("npm/grok.cmd")],
    )
}

fn zaman(v: &Value) -> Option<DateTime<Local>> {
    DateTime::parse_from_rfc3339(v.as_str()?).ok().map(|t| t.with_timezone(&Local))
}

fn donem_turu(donem: Option<&str>) -> (Tur, Option<u32>) {
    match donem.map(|d| d.to_ascii_lowercase()) {
        Some(d) if d.starts_with("week") => (Tur::Hafta, Some(10080)),
        Some(d) if d.starts_with("month") => (Tur::Ay, None),
        _ => (Tur::Diger, None),
    }
}

/// `grok usage --json` çıktısı.
pub fn kullanim_coz(v: &Value) -> Sonuc {
    let yuzde = v["usedPercent"].as_f64().filter(|p| p.is_finite() && (0.0..=100.0).contains(p));
    if v["status"].as_str() != Some("ok") || !v["partialFailure"].is_null() || yuzde.is_none() {
        return Err(tf("hata.taninmadi", &[("ad", "grok")]));
    }
    let (tur, dk) = donem_turu(v["period"].as_str());
    Ok(vec![Pencere::yeni(tur, None, yuzde.unwrap(), zaman(&v["resetsAt"])).uzunluk(dk)])
}

/// `_x.ai/billing` sonucu: güncel iç içe `config` biçimi ya da eski `monthlyLimit` biçimi.
pub fn fatura_coz(r: &Value) -> Sonuc {
    let c = &r["config"];
    if c.is_object() {
        let yuzde = c["creditUsagePercent"].as_f64().or_else(|| {
            let (k, s) = (c["onDemandUsed"]["val"].as_f64()?, c["onDemandCap"]["val"].as_f64()?);
            (s > 0.0).then(|| k / s * 100.0)
        });
        let Some(yuzde) = yuzde else { return Err(tf("hata.taninmadi", &[("ad", "grok")])) };
        let (bas, son) = (zaman(&c["currentPeriod"]["start"]), zaman(&c["currentPeriod"]["end"]).or_else(|| zaman(&c["billingPeriodEnd"])));
        let dk = match (bas, son) {
            (Some(b), Some(s)) if s > b => u32::try_from((s - b).num_minutes()).ok().filter(|d| *d > 0),
            _ => None,
        };
        let tur = match dk {
            Some(d) if (10000..=10200).contains(&d) => Tur::Hafta,
            Some(d) if d > 40000 => Tur::Ay,
            _ => donem_turu(c["currentPeriod"]["type"].as_str()).0,
        };
        return Ok(vec![Pencere::yeni(tur, None, yuzde.clamp(0.0, 100.0), son).uzunluk(dk)]);
    }
    let (kullanilan, sinir) = (r["usage"]["totalUsed"]["val"].as_f64(), r["monthlyLimit"]["val"].as_f64());
    match (kullanilan, sinir) {
        (Some(k), Some(s)) if s > 0.0 => {
            let son = zaman(&r["billingCycle"]["billingPeriodEnd"]);
            let bas = zaman(&r["billingCycle"]["billingPeriodStart"]);
            let dk = match (bas, son) {
                (Some(b), Some(s)) if s > b => u32::try_from((s - b).num_minutes()).ok().filter(|d| *d > 0),
                _ => None,
            };
            Ok(vec![Pencere::yeni(Tur::Ay, None, (k / s * 100.0).clamp(0.0, 100.0), son).uzunluk(dk)])
        }
        _ => Err(tf("hata.taninmadi", &[("ad", "grok")])),
    }
}

fn kullanim(exe: &std::path::Path) -> Sonuc {
    let mut c = komut(exe);
    c.args(["usage", "--json"]);
    kullanim_coz(&calistir_json(c)?)
}

fn acp(exe: &std::path::Path) -> Sonuc {
    let mut c = komut(exe);
    c.args(["agent", "stdio"]);
    let mut cocuk = baslat(c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()))?;
    let mut giris = cocuk.stdin.take().unwrap();
    let rx = satir_okuyucu(cocuk.stdout.take().unwrap());
    let mut gonder = |m: Value| writeln!(giris, "{m}").and_then(|_| giris.flush()).map_err(|h| h.to_string());
    let sonuc = (|| {
        gonder(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "1",
            "clientCapabilities": {"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false}}}))?;
        let son = Instant::now() + Duration::from_secs(15);
        loop {
            // sürekli satır yazan süreçte de süre dolunca çık
            let yok = || tf("hata.yanit_yok", &[("ad", "grok")]);
            let kalan = son.checked_duration_since(Instant::now()).ok_or_else(yok)?;
            let satir = rx.recv_timeout(kalan).map_err(|_| yok())?;
            let Ok(d) = serde_json::from_str::<Value>(&satir) else { continue };
            if !d["error"].is_null() && matches!(d["id"].as_i64(), Some(1) | Some(2)) {
                let m = d["error"]["message"].as_str().unwrap_or_default();
                return Err(if m.contains("grok login") { t("hata.oturum_yok") } else { m.chars().take(150).collect() });
            }
            match d["id"].as_i64() {
                Some(1) => gonder(json!({"jsonrpc": "2.0", "id": 2, "method": "_x.ai/billing", "params": {}}))?,
                Some(2) => return fatura_coz(&d["result"]),
                _ => {}
            }
        }
    })();
    agaci_kapat(&mut cocuk);
    sonuc
}

pub fn oku() -> Sonuc {
    let exe = yol().ok_or_else(|| tf("hata.bulunamadi", &[("ad", "grok")]))?;
    // yedek yol oturum yok diyorsa o daha anlamlı ("grok login" gerekiyor); yoksa ilk hata
    kullanim(&exe).or_else(|ilk| acp(&exe).map_err(|h| if h == t("hata.oturum_yok") { h } else { ilk }))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kullanim_json() {
        let v = json!({"status": "ok", "usedPercent": 37.5, "period": "weekly", "resetsAt": "2026-12-15T00:00:00Z", "partialFailure": null});
        let p = kullanim_coz(&v).unwrap();
        assert_eq!((p[0].tur, p[0].kalan, p[0].uzunluk_dk), (Tur::Hafta, 62, Some(10080)));
        assert!(p[0].sifirlanma.is_some());
        assert!(kullanim_coz(&json!({"status": "error"})).is_err());
        assert!(kullanim_coz(&json!({"status": "ok", "usedPercent": 10, "partialFailure": {"x": 1}})).is_err());
    }

    #[test]
    fn fatura_yeni_ve_eski() {
        let yeni = json!({"config": {"creditUsagePercent": 20.0,
            "currentPeriod": {"start": "2026-12-08T00:00:00Z", "end": "2026-12-15T00:00:00Z"}}});
        let p = fatura_coz(&yeni).unwrap();
        assert_eq!((p[0].tur, p[0].kalan, p[0].uzunluk_dk), (Tur::Hafta, 80, Some(10080)));
        let eski = json!({"billingCycle": {"billingPeriodStart": "2026-12-01T00:00:00Z", "billingPeriodEnd": "2027-01-01T00:00:00Z"},
            "monthlyLimit": {"val": 1000}, "usage": {"totalUsed": {"val": 250}}});
        let p = fatura_coz(&eski).unwrap();
        assert_eq!((p[0].tur, p[0].kalan), (Tur::Ay, 75));
    }
}
