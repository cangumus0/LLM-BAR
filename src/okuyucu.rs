//! Limitleri araçların kendi limit sorgularıyla okur: Claude ve agy'nin "/usage" komutu (agy'de Gemini
//! ve Claude/GPT kotaları ayrı),
//! Codex'in yerel uygulama sunucusu. Model çağırmaz, token harcamaz, giriş dosyalarını okumaz.
use crate::ayar::Ayar;
use crate::dil::{t, tf};
use crate::veri::{Arac, Durum, Pencere, Sonuc, Tur};
use chrono::{DateTime, Datelike, Local, NaiveDate, TimeZone};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const SURE: Duration = Duration::from_secs(45);
/// Gizli konsol: araçların alt süreçleri (eklenti sunucuları, kabuklar) bu konsolu miras alır.
/// CREATE_NO_WINDOW kullanılınca torunlar kendine yeni ve görünür konsol açıyordu (2026-12-12).
const CREATE_NEW_CONSOLE: u32 = 0x10;
const SW_HIDE: u16 = 0;

pub(crate) fn ev() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default()
}

pub(crate) fn ortam(ad: &str) -> PathBuf {
    std::env::var_os(ad).map(PathBuf::from).unwrap_or_default()
}

/// Önce bilinen yerlere, sonra PATH'e bakar.
pub(crate) fn bul(adlar: &[&str], sabit: &[PathBuf]) -> Option<PathBuf> {
    if let Some(y) = sabit.iter().find(|y| y.is_file()) {
        return Some(y.clone());
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .flat_map(|d| adlar.iter().map(move |a| d.join(a)))
        .find(|y| y.is_file())
}

fn yol(arac: Arac) -> Option<PathBuf> {
    match arac {
        Arac::Claude => bul(&["claude.exe", "claude.cmd"], &[ev().join(".local/bin/claude.exe")]),
        Arac::Codex => bul(&["codex.cmd", "codex.exe"], &[ortam("APPDATA").join("npm/codex.cmd")]),
        Arac::Gemini | Arac::AgyDiger => bul(&["agy.exe"], &[ortam("LOCALAPPDATA").join("agy/bin/agy.exe")]),
        Arac::GrokBuild => crate::grok::yol(),
    }
}

pub fn kurulu(arac: Arac) -> bool {
    yol(arac).is_some()
}

pub(crate) fn komut(exe: &Path) -> Command {
    let mut c = Command::new(exe);
    // Geçici klasörde çalışır ki proje hook'ları ve talimatları yüklenmesin.
    c.current_dir(std::env::temp_dir())
        .creation_flags(CREATE_NEW_CONSOLE)
        .show_window(SW_HIDE)
        .stdin(Stdio::null());
    c
}

/// Süreci başlatır ve iş nesnesine bağlar: uygulama kapanınca alt süreçler (torunlar dahil) de kapanır.
pub(crate) fn baslat(c: &mut Command) -> Result<Child, String> {
    let cocuk = c.spawn().map_err(|h| h.to_string())?;
    crate::win::ise_bagla(&cocuk);
    Ok(cocuk)
}

pub(crate) fn agaci_kapat(c: &mut Child) {
    // tam yol: çalışma klasöründeki (ör. İndirilenler) aynı adlı bir dosya çalıştırılmasın
    let taskkill = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
        .join("System32")
        .join("taskkill.exe");
    let _ = komut(&taskkill)
        .args(["/T", "/F", "/PID", &c.id().to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = c.kill();
    let _ = c.wait();
}

/// Akışı satır satır okuyup kanala gönderir. UTF-8 olmayan baytlar (ör. yerel kod sayfasıyla yazılmış
/// hata mesajları) okumayı kesmez, yerine "�" konur.
pub(crate) fn satir_okuyucu<R: Read + Send + 'static>(akis: R) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut okuyucu = BufReader::new(akis);
        let mut tampon = Vec::new();
        loop {
            tampon.clear();
            match okuyucu.read_until(b'\n', &mut tampon) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let satir = String::from_utf8_lossy(&tampon).trim_end_matches(['\r', '\n']).to_string();
                    if tx.send(satir).is_err() {
                        break;
                    }
                }
            }
        }
    });
    rx
}

/// Akışın tamamını ayrı iş parçacığında okur; sonuç kanaldan gelir (bekleyen torun süreç akışı açık
/// tutsa bile çağıran taraf süre sınırıyla bekleyebilsin diye).
fn hepsini_oku<R: Read + Send + 'static>(mut akis: R) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = akis.read_to_end(&mut b);
        let _ = tx.send(String::from_utf8_lossy(&b).into_owned());
    });
    rx
}

/// Komutu çalıştırır, çıktısını JSON olarak döner; SURE içinde bitmezse süreç ağacını kapatır.
pub(crate) fn calistir_json(mut c: Command) -> Result<Value, String> {
    let mut cocuk = baslat(c.stdout(Stdio::piped()).stderr(Stdio::piped()))?;
    let o = hepsini_oku(cocuk.stdout.take().unwrap());
    let e = hepsini_oku(cocuk.stderr.take().unwrap());
    let son = Instant::now() + SURE;
    let durum = loop {
        match cocuk.try_wait() {
            Ok(Some(d)) => break d,
            Ok(None) if Instant::now() > son => {
                agaci_kapat(&mut cocuk);
                return Err(t("hata.zaman_asimi"));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(h) => {
                agaci_kapat(&mut cocuk);
                return Err(h.to_string());
            }
        }
    };
    // Süreç bitti ama akışı miras alan bir torun açık tutuyorsa okuma bitmez: kalan süre kadar bekle,
    // yetmezse ağacı kapatıp akışları serbest bırak.
    let bekle = |rx: &mpsc::Receiver<String>, sure: Duration| rx.recv_timeout(sure).ok();
    let kalan = son.saturating_duration_since(Instant::now()).max(Duration::from_secs(2));
    let (mut stdout, mut stderr) = (bekle(&o, kalan), bekle(&e, Duration::from_millis(500)));
    if stdout.is_none() || stderr.is_none() {
        agaci_kapat(&mut cocuk);
        stdout = stdout.or_else(|| bekle(&o, Duration::from_secs(2)));
        stderr = stderr.or_else(|| bekle(&e, Duration::from_secs(2)));
    }
    let (stdout, stderr) = (stdout.unwrap_or_default(), stderr.unwrap_or_default());
    if !durum.success() {
        let m = if stderr.trim().is_empty() { stdout } else { stderr };
        let m: String = m.trim().chars().take(200).collect();
        return Err(if m.is_empty() { format!("çıkış kodu {:?}", durum.code()) } else { m });
    }
    serde_json::from_str(&stdout).map_err(|_| tf("hata.taninmadi", &[("ad", "JSON")]))
}

// ---------------------------------------------------------------- Claude

/// "Dec 10, 11:19pm", "Dec 15, 12am" ya da "11pm"; yıl yazmadığı için en yakın gelecek seçilir.
pub fn claude_tarih(metin: &str, simdi: DateTime<Local>) -> Option<DateTime<Local>> {
    let re = Regex::new(r"^(?:([A-Z][a-z]{2}) (\d{1,2})(?:,| at) )?(\d{1,2})(?::(\d{2}))?(am|pm)").unwrap();
    let m = re.captures(metin.trim())?;
    let saat = m[3].parse::<u32>().ok()? % 12 + if &m[5] == "pm" { 12 } else { 0 };
    let dk = m.get(4).map_or(0, |x| x.as_str().parse().unwrap_or(0));
    let yerel = |t: chrono::NaiveDateTime| Local.from_local_datetime(&t).earliest();
    match (m.get(1), m.get(2)) {
        (Some(ay), Some(gun)) => {
            let aylar = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            let ay = aylar.iter().position(|a| *a == ay.as_str())? as u32 + 1;
            let gun: u32 = gun.as_str().parse().ok()?;
            // geçen, bu ve gelecek yıl adaylarından 30 günden eski olmayan en yakını (1 Ocak'ta "Dec 31" geçen yıldır)
            [simdi.year() - 1, simdi.year(), simdi.year() + 1]
                .into_iter()
                .filter_map(|y| yerel(NaiveDate::from_ymd_opt(y, ay, gun)?.and_hms_opt(saat, dk, 0)?))
                .filter(|t| *t >= simdi - chrono::Duration::days(30))
                .min()
        }
        _ => {
            // takvim gününe göre ilerle ki yaz saati geçişinde saat kaymasın
            let bugun = simdi.date_naive();
            let t = yerel(bugun.and_hms_opt(saat, dk, 0)?)?;
            if t >= simdi - chrono::Duration::minutes(5) { Some(t) } else { yerel(bugun.succ_opt()?.and_hms_opt(saat, dk, 0)?) }
        }
    }
}

/// "Current session: 31% used · ... · resets Dec 13, 4:20am (Europe/Istanbul)" satırları.
/// "Current week (Fable): ..." gibi modele özel satırlar ek limit olarak gelir.
pub fn claude_coz(metin: &str, simdi: DateTime<Local>) -> Sonuc {
    let re = Regex::new(r"(?m)^Current ([^:\n]+): (\d+(?:\.\d+)?)% used(?:[^\n]*? · resets ([^\n]+))?").unwrap();
    let mut v = Vec::new();
    for m in re.captures_iter(metin) {
        let ad = m[1].trim();
        let kullanilan: f64 = m[2].parse().unwrap_or(0.0);
        let t = m.get(3).and_then(|x| claude_tarih(x.as_str(), simdi));
        let parantez = ad.find('(').map(|i| ad[i + 1..].trim_end_matches(')').trim().to_string());
        let (tur, ek) = if ad == "session" {
            (Tur::BesSaat, None)
        } else if ad.starts_with("week") {
            let ek = parantez.filter(|p| p != "all models").map(|p| {
                let p = p.trim_end_matches(" only").to_string();
                let mut c = p.chars();
                c.next().map_or(p.clone(), |f| f.to_uppercase().collect::<String>() + c.as_str())
            });
            (Tur::Hafta, ek)
        } else {
            (Tur::Diger, Some(ad.to_string()))
        };
        v.push(Pencere::yeni(tur, ek, kullanilan, t));
    }
    if v.is_empty() { Err(tf("hata.taninmadi", &[("ad", "Claude")])) } else { Ok(v) }
}

fn claude() -> Sonuc {
    let exe = yol(Arac::Claude).ok_or_else(|| tf("hata.bulunamadi", &[("ad", "claude")]))?;
    let mut c = komut(&exe);
    // Hook ve eklenti sunucuları kapalı: yoksa her sorguda oturum hook'ları ve MCP sunucuları çalışıyordu.
    c.args(["-p", "/usage", "--output-format", "json", "--settings", r#"{"disableAllHooks":true}"#,
            "--strict-mcp-config", "--mcp-config", r#"{"mcpServers":{}}"#]);
    let v = calistir_json(c)?;
    claude_coz(v["result"].as_str().ok_or_else(|| tf("hata.taninmadi", &[("ad", "Claude")]))?, Local::now())
}

// ---------------------------------------------------------------- agy (Gemini + Claude/GPT)

fn agy_grup_pencereleri(gruplar: &[&Value]) -> Vec<Pencere> {
    let mut sonuc = Vec::new();
    for (i, g) in gruplar.iter().enumerate() {
        // birden çok grup varsa ilki ana, diğerleri ek limit
        let ek = (i > 0).then(|| g["name"].as_str().unwrap_or("").to_string());
        for b in g["buckets"].as_array().into_iter().flatten() {
            let tur = match b["window"].as_str() {
                Some("5h") => Tur::BesSaat,
                Some("weekly") => Tur::Hafta,
                _ => Tur::Diger,
            };
            let kalan = b["remaining_fraction"].as_f64().unwrap_or(0.0);
            let t = b["reset_time"]
                .as_str()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|t| t.with_timezone(&Local));
            sonuc.push(Pencere::yeni(tur, ek.clone(), 100.0 * (1.0 - kalan), t));
        }
    }
    sonuc
}

/// agy kotası gruplara ayrılır: "Gemini Models" ve "Claude and GPT models".
/// Dönen değer: (Gemini, Claude/GPT).
pub fn agy_coz(v: &Value) -> (Sonuc, Sonuc) {
    let Some(gruplar) = v["command"]["data"]["groups"].as_array() else {
        let h = tf("hata.taninmadi", &[("ad", "agy")]);
        return (Err(h.clone()), Err(h));
    };
    let (gemini, diger): (Vec<&Value>, Vec<&Value>) =
        gruplar.iter().partition(|g| g["name"].as_str().is_some_and(|n| n.starts_with("Gemini")));
    let (g, d) = (agy_grup_pencereleri(&gemini), agy_grup_pencereleri(&diger));
    (
        if g.is_empty() { Err(tf("hata.taninmadi", &[("ad", "agy")])) } else { Ok(g) },
        if d.is_empty() { Err(tf("hata.taninmadi", &[("ad", "agy")])) } else { Ok(d) },
    )
}

fn agy() -> (Sonuc, Sonuc) {
    let Some(exe) = yol(Arac::Gemini) else {
        let h = tf("hata.bulunamadi", &[("ad", "agy")]);
        return (Err(h.clone()), Err(h));
    };
    let mut c = komut(&exe);
    c.args(["-p", "/usage", "--output-format", "json", "--print-timeout", "40s"]);
    match calistir_json(c) {
        Ok(v) => agy_coz(&v),
        Err(h) => (Err(h.clone()), Err(h)),
    }
}

// ---------------------------------------------------------------- Codex

fn codex_limit(r: &Value, ek: Option<String>, v: &mut Vec<Pencere>) {
    for p in [&r["primary"], &r["secondary"]] {
        if p.is_null() {
            continue;
        }
        let tur = match p["windowDurationMins"].as_i64() {
            Some(300) => Tur::BesSaat,
            Some(10080) => Tur::Hafta,
            _ => Tur::Diger,
        };
        let t = p["resetsAt"].as_i64().and_then(|s| Local.timestamp_opt(s, 0).single());
        let dk = p["windowDurationMins"].as_u64().and_then(|d| u32::try_from(d).ok()).filter(|d| *d > 0);
        v.push(Pencere::yeni(tur, ek.clone(), p["usedPercent"].as_f64().unwrap_or(0.0), t).uzunluk(dk));
    }
}

pub fn codex_coz(r: &Value) -> Sonuc {
    let mut v = Vec::new();
    match r["rateLimitsByLimitId"].as_object() {
        Some(harita) if !harita.is_empty() => {
            // "codex" ana limit; başka kimlikler (modele özel limitler) ek limit olur
            let mut anahtarlar: Vec<&String> = harita.keys().collect();
            anahtarlar.sort_by_key(|k| (k.as_str() != "codex", k.to_string()));
            for k in anahtarlar {
                let l = &harita[k];
                let ek = (k != "codex").then(|| l["limitName"].as_str().unwrap_or(k).to_string());
                codex_limit(l, ek, &mut v);
            }
        }
        _ => codex_limit(&r["rateLimits"], None, &mut v),
    }
    if v.is_empty() { Err(tf("hata.taninmadi", &[("ad", "Codex")])) } else { Ok(v) }
}

fn codex() -> Sonuc {
    let exe = yol(Arac::Codex).ok_or_else(|| tf("hata.bulunamadi", &[("ad", "codex")]))?;
    // .cmd dosyasını Rust kendisi güvenli kaçışla (cmd /d /c) çalıştırır: yoldaki & gibi karakterler bölünmez,
    // kullanıcının cmd AutoRun komutu çalışmaz
    let mut c = komut(&exe);
    c.arg("app-server");
    let mut cocuk = baslat(c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()))?;
    let mut giris = cocuk.stdin.take().unwrap();
    let rx = satir_okuyucu(cocuk.stdout.take().unwrap());
    let mut gonder = |m: Value| -> Result<(), String> {
        writeln!(giris, "{m}").and_then(|_| giris.flush()).map_err(|h| h.to_string())
    };
    let sonuc = (|| {
        gonder(json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "ai-limit", "version": "2"}}}))?;
        let son = Instant::now() + SURE;
        loop {
            // sürekli bildirim yazan sunucuda da süre dolunca çık
            let yok = || tf("hata.yanit_yok", &[("ad", "Codex")]);
            let kalan = son.checked_duration_since(Instant::now()).ok_or_else(yok)?;
            let satir = rx.recv_timeout(kalan).map_err(|_| yok())?;
            let Ok(d) = serde_json::from_str::<Value>(&satir) else { continue };
            let id = d["id"].as_i64();
            if matches!(id, Some(1) | Some(2)) && !d["error"].is_null() {
                return Err(d["error"]["message"].as_str().unwrap_or("Codex hatası").chars().take(200).collect());
            }
            match id {
                Some(1) => {
                    gonder(json!({"method": "initialized"}))?;
                    gonder(json!({"id": 2, "method": "account/rateLimits/read"}))?;
                }
                Some(2) => return codex_coz(&d["result"]),
                _ => {}
            }
        }
    })();
    agaci_kapat(&mut cocuk);
    sonuc
}

// ---------------------------------------------------------------- hepsi

/// Seçili araçları aynı anda okur; biri okunamazsa diğerleri yine gelir.
/// agy bir kez çağrılır, yanıtı Gemini ve Claude/GPT olarak ikiye bölünür.
pub fn oku(a: &Ayar) -> Durum {
    // bu bilgisayarda kurulu olmayan araç hiç sorgulanmaz ve kartı gösterilmez
    let var = |x: Arac| x.secili(a) && kurulu(x);
    let c = var(Arac::Claude).then(|| std::thread::spawn(claude));
    let x = var(Arac::Codex).then(|| std::thread::spawn(codex));
    let (gem_ac, dig_ac) = (var(Arac::Gemini), var(Arac::AgyDiger));
    let g = (gem_ac || dig_ac).then(|| std::thread::spawn(agy));
    let gr = var(Arac::GrokBuild).then(|| std::thread::spawn(crate::grok::oku));
    let bekle = |i: std::thread::JoinHandle<Sonuc>| i.join().unwrap_or_else(|_| Err("okuyucu çöktü".into()));
    let mut araclar = BTreeMap::new();
    if let Some(i) = c {
        araclar.insert(Arac::Claude, bekle(i));
    }
    if let Some(i) = x {
        araclar.insert(Arac::Codex, bekle(i));
    }
    if let Some(i) = g {
        let (gem, dig) = i.join().unwrap_or_else(|_| (Err("okuyucu çöktü".into()), Err("okuyucu çöktü".into())));
        if gem_ac {
            araclar.insert(Arac::Gemini, gem);
        }
        if dig_ac {
            araclar.insert(Arac::AgyDiger, dig);
        }
    }
    if let Some(i) = gr {
        araclar.insert(Arac::GrokBuild, bekle(i));
    }
    Durum { zaman: Local::now(), araclar }
}

#[cfg(test)]
mod testler {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn claude_satirlari() {
        let simdi = Local.with_ymd_and_hms(2026, 12, 13, 1, 0, 0).unwrap();
        let m = "Current session: 31% used · 1h 34m of 5h · resets Dec 13, 4:20am (Europe/Istanbul)\n\
                 Current week (all models): 36% used · day 6 of 7 · resets Dec 15, 12am (Europe/Istanbul)\n\
                 Current week (Fable only): 80% used · resets Dec 15, 12am (Europe/Istanbul)\n";
        let p = claude_coz(m, simdi).unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!((p[0].tur, p[0].kalan), (Tur::BesSaat, 69));
        assert_eq!(p[0].sifirlanma.unwrap().hour(), 4);
        assert_eq!((p[1].tur, p[1].ek.clone(), p[1].kalan), (Tur::Hafta, None, 64));
        assert_eq!(p[1].sifirlanma.unwrap().day(), 15);
        assert_eq!(p[2].ek.as_deref(), Some("Fable"));
        assert_eq!(p[2].kalan, 20);
    }

    #[test]
    fn claude_yil_donumu() {
        let simdi = Local.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap();
        assert_eq!(claude_tarih("Jan 2, 3pm", simdi).unwrap().year(), 2027);
        assert_eq!(claude_tarih("11am", simdi).unwrap().day(), 31);
    }

    #[test]
    fn claude_gecen_yil_ve_sifir_uzunluk() {
        // 1 Ocak'ta görülen "Dec 31" geçen yılın son günüdür, bir yıl sonrası değil
        let simdi = Local.with_ymd_and_hms(2027, 1, 1, 0, 1, 0).unwrap();
        let t = claude_tarih("Dec 31, 11:59pm", simdi).unwrap();
        assert_eq!((t.year(), t.month(), t.day()), (2026, 12, 31));
        // uzunluğu sıfır gelen pencere tempo üretmez (sıfıra bölme yok)
        let r = json!({"rateLimits": {"primary": {"usedPercent": 50, "windowDurationMins": 0, "resetsAt": 1797116761}}});
        let p = codex_coz(&r).unwrap();
        assert_eq!(p[0].uzunluk_dk, None);
        assert_eq!(p[0].tempo(), None);
    }

    #[test]
    fn codex_ek_limit() {
        let r = json!({"rateLimitsByLimitId": {
            "codex": {"primary": {"usedPercent": 98, "windowDurationMins": 300, "resetsAt": 1797116761},
                      "secondary": {"usedPercent": 31, "windowDurationMins": 10080}},
            "gpt-x": {"limitName": "GPT-X", "secondary": {"usedPercent": 50, "windowDurationMins": 10080}}}});
        let p = codex_coz(&r).unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!((p[0].tur, p[0].kalan), (Tur::BesSaat, 2));
        assert_eq!(p[2].ek.as_deref(), Some("GPT-X"));
    }

    #[test]
    fn agy_iki_grup() {
        let v = json!({"command": {"data": {"groups": [
            {"name": "Gemini Models", "buckets": [
                {"window": "weekly", "remaining_fraction": 0.248, "reset_time": "2026-12-13T15:40:07Z"},
                {"window": "5h", "remaining_fraction": 1}]},
            {"name": "Claude and GPT models", "buckets": [{"window": "5h", "remaining_fraction": 1}]}]}}});
        let (g, d) = agy_coz(&v);
        let (g, d) = (g.unwrap(), d.unwrap());
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].tur, g[0].kalan), (Tur::Hafta, 25));
        assert_eq!((g[1].tur, g[1].kalan), (Tur::BesSaat, 100));
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].tur, d[0].ek.clone(), d[0].kalan), (Tur::BesSaat, None, 100));
    }
}
