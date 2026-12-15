//! Simge, sağ tık menüsü ve tek bir kenarlıksız pencere (kart ve sekmeli ayarlar aynı pencerede).
use crate::ayar::{Ayar, Goster, Oncelik, ARALIKLAR};
use crate::dil::{self, t, tf, yuzde};
use crate::gecmis::{self, Gecmis, Kesit};
use crate::logo::Logo;
use crate::veri::{self, Arac, Durum, Pencere};
use crate::{okuyucu, servis, simge, win};
use ab_glyph::FontVec;
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontFamily, FontId, Frame, Key, Layout, Margin, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Vec2, ViewportCommand,
};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::collections::BTreeMap;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

// Neon kart tasarımının renkleri
const ARKA: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x21);
const KART: Color32 = Color32::from_rgb(0x25, 0x25, 0x2c);
const YAZI: Color32 = Color32::from_rgb(0xf3, 0xf3, 0xf6);
const SOLUK: Color32 = Color32::from_rgb(0x8e, 0x8e, 0x9c);
const BOS: Color32 = Color32::from_rgb(0x35, 0x35, 0x40);
const KENAR: Color32 = Color32::from_rgb(0x34, 0x34, 0x3e);
const ETIKET: Color32 = Color32::from_rgb(0xc4, 0xc4, 0xd0);
const HOVER: Color32 = Color32::from_rgb(0x32, 0x32, 0x3c);
const HATA: Color32 = Color32::from_rgb(0xe5, 0x53, 0x4b);
const SECILI: Color32 = Color32::from_rgb(0x4b, 0x4b, 0x5c);
const YESIL: Color32 = Color32::from_rgb(46, 160, 67);
const SARI: Color32 = Color32::from_rgb(210, 153, 34);
const KIRMIZI: Color32 = Color32::from_rgb(207, 34, 46);

const G: f32 = 356.0; // pencere genişliği (nokta)
const PAD: i8 = 14;
const KENAR_BOSLUK: f32 = 12.0; // pencere ile ekran kenarı arası
/// Geçmiş grafiğindeki çizgiler; kalan yüzdenin yeşil/sarı/kırmızısıyla karışmasın.
const SERI_RENK: [Color32; 4] = [
    Color32::from_rgb(88, 166, 255),
    Color32::from_rgb(192, 132, 252),
    Color32::from_rgb(240, 136, 62),
    Color32::from_rgb(86, 212, 221),
];
const SERVIS_ARALIK: Duration = Duration::from_secs(300);

fn renk(kalan: Option<u8>, a: &Ayar) -> Color32 {
    let [r, g, b] = veri::renk_rgb(kalan, a);
    Color32::from_rgb(r, g, b)
}

fn karistir(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn normal(boyut: f32) -> FontId {
    FontId::new(boyut, FontFamily::Proportional)
}

fn kalin(boyut: f32) -> FontId {
    FontId::new(boyut, FontFamily::Name("sb".into()))
}

enum Olay {
    Tepsi(TrayIconEvent),
    Menu(MenuEvent),
    Kisayol,
}

#[derive(PartialEq, Clone, Copy)]
enum Gorunum {
    Kart,
    Ayarlar,
    Gecmis,
}

#[derive(PartialEq, Clone, Copy)]
enum Sekme {
    Genel,
    Gorunum,
    Araclar,
    Hakkinda,
}

struct MenuOgeleri {
    ac: MenuItem,
    yenile: MenuItem,
    oto: CheckMenuItem,
    ayarlar: MenuItem,
    cik: MenuItem,
}

pub struct Uygulama {
    ayar: Ayar,
    paylasilan: Arc<Mutex<Ayar>>,
    /// Ayarlar açıkken düzenlenen kopya; simge ve dil bunu canlı önizler. Kaydet'e kadar dosyaya yazılmaz.
    taslak: Option<Ayar>,
    taslak_oto_baslat: bool,
    oto_baslat: bool,
    kurulu: [bool; 5],
    logolar: Vec<egui::TextureHandle>,
    gorunum: Gorunum,
    sekme: Sekme,
    /// Genel sekmesindeki dil listesi açık mı
    dil_listesi: bool,
    durum: Option<Durum>,
    gecmis: Arc<Mutex<Gecmis>>,
    /// Geçmiş grafiğinin kapsadığı süre (saat)
    gecmis_saat: i64,
    sorunlar: Arc<Mutex<BTreeMap<Arac, String>>>,
    servis_tx: mpsc::Sender<()>,
    yenileniyor: bool,
    /// Son yenileme isteğinin sıra numarası; yalnız ona ait sonuç gelince "yenileniyor" kalkar
    istek_no: u64,
    is_tx: mpsc::Sender<u64>,
    sonuc_rx: mpsc::Receiver<(u64, Durum)>,
    olay_rx: mpsc::Receiver<Olay>,
    tepsi: TrayIcon,
    menu: MenuOgeleri,
    kisayol: Option<GlobalHotKeyManager>,
    /// Şu an Windows'a kayıtlı kısayol
    kayitli: Option<HotKey>,
    /// Ayarlarda yeni kısayol bekleniyor (bu sırada eski kısayol kayıttan çıkarılır)
    tus_yakala: bool,
    /// Son yakalama denemesinin sorunu (kullanımda / geçersiz)
    kisayol_hata: Option<String>,
    font: Option<FontVec>,
    simge_anahtar: String,
    yazi_anahtar: String,
    etkin_dil: String,
    onizleme: Option<((u8, u8), Vec<egui::TextureHandle>)>,
    gorunur: bool,
    odak_alindi: bool,
    gizlendi: Option<Instant>,
    son_konum: Option<(i32, i32, i32)>,
    cikiyor: bool,
    /// --kart / --ayarlar ile açılışta gösterilecek görünüm
    baslangic: Option<Gorunum>,
}

pub fn calistir(baslangic: Option<&str>) {
    let baslangic = match baslangic {
        Some("kart") => Some(Gorunum::Kart),
        Some("ayarlar") => Some(Gorunum::Ayarlar),
        Some("gecmis") => Some(Gorunum::Gecmis),
        _ => None,
    };
    let secenekler = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AI limitleri")
            .with_inner_size([G, 420.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_taskbar(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            // eframe ilk kareden sonra pencereyi her durumda gösteriyor (with_visible(false) olsa da);
            // ekranın dışında ve odaksız doğsun ki açılışta hiçbir şey yanıp sönmesin. Kart açılırken
            // konumla() onu sağ alta taşır.
            .with_position([-32000.0, -32000.0])
            .with_active(false)
            .with_visible(false),
        ..Default::default()
    };
    let _ = eframe::run_native("AI limitleri", secenekler, Box::new(move |cc| Ok(Box::new(Uygulama::yeni(cc, baslangic)))));
}

/// Yazı tipleri. Çince/Japonca/Korece yazı tipleri büyük olduğu için yalnız gerekince (o dil seçiliyken
/// ya da dil listesi açıkken) yüklenir; gereken dilinki önce gelir.
fn yazi_tipleri(ctx: &egui::Context, dil: &str, cjk: bool) {
    let mut f = egui::FontDefinitions::default();
    let dizin = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
    let mut ekle = |ad: &str, dosya: &str| -> bool {
        match std::fs::read(dizin.join(dosya)) {
            Ok(b) => {
                f.font_data.insert(ad.into(), Arc::new(egui::FontData::from_owned(b)));
                true
            }
            Err(_) => false,
        }
    };
    let mut yedek: Vec<(&str, bool)> = vec![("sembol", ekle("sembol", "seguisym.ttf")), ("arial", ekle("arial", "arial.ttf"))];
    if cjk {
        let sira: &[(&str, &str)] = match dil {
            "ja" => &[("yugoth", "YuGothM.ttc"), ("yahei", "msyh.ttc"), ("malgun", "malgun.ttf")],
            "ko" => &[("malgun", "malgun.ttf"), ("yahei", "msyh.ttc"), ("yugoth", "YuGothM.ttc")],
            "zh-Hant" => &[("jhenghei", "msjh.ttc"), ("yahei", "msyh.ttc"), ("malgun", "malgun.ttf")],
            _ => &[("yahei", "msyh.ttc"), ("yugoth", "YuGothM.ttc"), ("malgun", "malgun.ttf")],
        };
        for (ad, dosya) in sira {
            yedek.push((ad, ekle(ad, dosya)));
        }
    }
    let (n, k) = (ekle("segoe", "segoeui.ttf"), ekle("segoe_sb", "seguisb.ttf"));
    let varsayilan = f.families[&FontFamily::Proportional].clone();
    let aile = |ilk: &[(&str, bool)]| -> Vec<String> {
        ilk.iter()
            .chain(yedek.iter())
            .filter(|(_, var)| *var)
            .map(|(a, _)| a.to_string())
            .chain(varsayilan.iter().cloned())
            .collect()
    };
    let prop = aile(&[("segoe", n)]);
    let sb = aile(&[("segoe_sb", k), ("segoe", n && !k)]);
    f.families.insert(FontFamily::Proportional, prop);
    f.families.insert(FontFamily::Name("sb".into()), sb);
    ctx.set_fonts(f);
}

fn isci(paylasilan: Arc<Mutex<Ayar>>, gecmis: Arc<Mutex<Gecmis>>, rx: mpsc::Receiver<u64>, tx: mpsc::Sender<(u64, Durum)>, ctx: egui::Context) {
    let mut son: Option<Instant> = None;
    let mut istenen = 0u64;
    loop {
        let istendi = match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(n) => {
                istenen = istenen.max(n);
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let a = paylasilan.lock().unwrap().clone();
        // ilk açılışta bir kez okur; sonra otomatik yenileme kapalıysa yalnız elle
        let vakti = son.is_none_or(|t| a.oto && t.elapsed() >= Duration::from_secs(a.aralik_dk as u64 * 60));
        if istendi || vakti {
            while let Ok(n) = rx.try_recv() {
                istenen = istenen.max(n);
            }
            let d = okuyucu::oku(&a);
            son = Some(Instant::now());
            let kopya = {
                let mut g = gecmis.lock().unwrap();
                g.ekle(&d);
                g.clone()
            };
            let _ = kopya.kaydet(); // yazılamazsa geçmiş yalnız bu oturumda kalır
            if tx.send((istenen, d)).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    }
}

fn servis_iscisi(paylasilan: Arc<Mutex<Ayar>>, sorunlar: Arc<Mutex<BTreeMap<Arac, String>>>, uyan: mpsc::Receiver<()>, ctx: egui::Context) {
    loop {
        let a = paylasilan.lock().unwrap().clone();
        let yeni = if a.servis {
            let secili: Vec<Arac> = Arac::HEPSI.into_iter().filter(|x| x.secili(&a)).collect();
            servis::oku(&secili)
        } else {
            BTreeMap::new()
        };
        let degisti = *sorunlar.lock().unwrap() != yeni;
        if degisti {
            *sorunlar.lock().unwrap() = yeni;
            ctx.request_repaint();
        }
        // ayar değişince hemen, yoksa 5 dakikada bir; uygulama kapanınca çık
        match uyan.recv_timeout(SERVIS_ARALIK) {
            Err(RecvTimeoutError::Disconnected) => return,
            _ => while uyan.try_recv().is_ok() {},
        }
    }
}

impl Uygulama {
    fn yeni(cc: &eframe::CreationContext<'_>, baslangic: Option<Gorunum>) -> Self {
        cc.egui_ctx.request_repaint();
        let ctx = cc.egui_ctx.clone();
        let mut ayar = Ayar::yukle();
        // bu bilgisayarda kurulu olmayan araçlar kapalı başlar (sonradan kurulursa ayarlardan açılır)
        let kapanacak: Vec<Arac> = Arac::HEPSI.into_iter().filter(|x| x.secili(&ayar) && !okuyucu::kurulu(*x)).collect();
        if !kapanacak.is_empty() && kapanacak.len() < Arac::HEPSI.iter().filter(|x| x.secili(&ayar)).count() {
            for x in kapanacak {
                x.sec(&mut ayar, false);
            }
            let _ = ayar.kaydet();
        }
        dil::sec(&ayar.dil);
        let etkin_dil = dil::etkin();
        ctx.set_visuals(egui::Visuals::dark());
        ctx.global_style_mut(|s| {
            s.interaction.selectable_labels = false;
            s.spacing.item_spacing = Vec2::new(6.0, 0.0);
        });

        let (olay_tx, olay_rx) = mpsc::channel();
        {
            let (t, c) = (olay_tx.clone(), ctx.clone());
            TrayIconEvent::set_event_handler(Some(move |e| {
                let _ = t.send(Olay::Tepsi(e));
                c.request_repaint();
            }));
            let (t, c) = (olay_tx.clone(), ctx.clone());
            MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
                let _ = t.send(Olay::Menu(e));
                c.request_repaint();
            })));
            let (t, c) = (olay_tx, ctx.clone());
            GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
                if e.state == HotKeyState::Pressed {
                    let _ = t.send(Olay::Kisayol);
                    c.request_repaint();
                }
            }));
        }

        let menu = MenuOgeleri {
            ac: MenuItem::new(t("menu.ac"), true, None),
            yenile: MenuItem::new(t("menu.yenile"), true, None),
            oto: CheckMenuItem::new(tf("menu.oto", &[("dk", &ayar.aralik_dk.to_string())]), true, ayar.oto, None),
            ayarlar: MenuItem::new(t("menu.ayarlar"), true, None),
            cik: MenuItem::new(t("menu.cik"), true, None),
        };
        let m = Menu::new();
        let _ = m.append_items(&[
            &menu.ac,
            &PredefinedMenuItem::separator(),
            &menu.yenile,
            &menu.oto,
            &menu.ayarlar,
            &PredefinedMenuItem::separator(),
            &menu.cik,
        ]);
        let font = simge::yazi_tipi();
        let logolar = Logo::HEPSI
            .iter()
            .filter_map(|l| {
                let px = l.ciz(64)?;
                let img = egui::ColorImage::from_rgba_premultiplied([64, 64], &px);
                Some(ctx.load_texture(format!("logo{l:?}"), img, egui::TextureOptions::LINEAR))
            })
            .collect();
        // Windows açılışında Explorer bildirim alanı hazır olmayabilir; 20 kez dene
        let ilk_px = simge::ciz(None, [120, 120, 120], font.as_ref());
        let mut tepsi = None;
        for deneme in 0..20 {
            if deneme > 0 {
                std::thread::sleep(Duration::from_millis(500));
            }
            let mut b = TrayIconBuilder::new()
                .with_tooltip(t("ipucu.yukleniyor"))
                .with_menu(Box::new(m.clone()))
                .with_menu_on_left_click(false);
            if let Ok(i) = Icon::from_rgba(ilk_px.clone(), simge::BOY, simge::BOY) {
                b = b.with_icon(i);
            }
            if let Ok(kurulan) = b.build() {
                tepsi = Some(kurulan);
                break;
            }
        }
        let Some(tepsi) = tepsi else {
            std::process::exit(1);
        };

        let kisayol = GlobalHotKeyManager::new().ok();

        let paylasilan = Arc::new(Mutex::new(ayar.clone()));
        let sorunlar = Arc::new(Mutex::new(BTreeMap::new()));
        let (is_tx, is_rx) = mpsc::channel();
        let (sonuc_tx, sonuc_rx) = mpsc::channel();
        let (servis_tx, servis_rx) = mpsc::channel();
        let gecmis = Arc::new(Mutex::new(Gecmis::yukle()));
        {
            let (p, g, c) = (paylasilan.clone(), gecmis.clone(), ctx.clone());
            std::thread::spawn(move || isci(p, g, is_rx, sonuc_tx, c));
            let (p, s, c) = (paylasilan.clone(), sorunlar.clone(), ctx.clone());
            std::thread::spawn(move || servis_iscisi(p, s, servis_rx, c));
        }

        let mut u = Uygulama {
            ayar,
            paylasilan,
            taslak: None,
            taslak_oto_baslat: false,
            oto_baslat: win::otomatik_baslat(),
            kurulu: [true; 5],
            logolar,
            gorunum: Gorunum::Kart,
            sekme: Sekme::Genel,
            dil_listesi: false,
            durum: None,
            gecmis,
            gecmis_saat: 24,
            sorunlar,
            servis_tx,
            yenileniyor: true,
            istek_no: 0,
            is_tx,
            sonuc_rx,
            olay_rx,
            tepsi,
            menu,
            kisayol,
            kayitli: None,
            tus_yakala: false,
            kisayol_hata: None,
            font,
            simge_anahtar: String::new(),
            yazi_anahtar: String::new(),
            etkin_dil,
            onizleme: None,
            gorunur: false,
            odak_alindi: false,
            // Windows açılışında Instant alt taşmasını önlemek için None başlar
            gizlendi: None,
            son_konum: None,
            cikiyor: false,
            baslangic,
        };
        u.kisayolu_uygula();
        u.yazilari_uygula(&ctx);
        u
    }

    fn etkin_ayar(&self) -> &Ayar {
        self.taslak.as_ref().unwrap_or(&self.ayar)
    }

    fn yenile(&mut self) {
        self.yenileniyor = true;
        self.istek_no += 1;
        let _ = self.is_tx.send(self.istek_no);
    }

    /// Kaydedilmiş ayara göre kısayolu Windows'a kaydeder; tuş değiştiyse eskisini bırakır.
    /// Ayarlarda yeni kısayol beklenirken hiçbiri kayıtlı tutulmaz.
    fn kisayolu_uygula(&mut self) {
        let Some(m) = &self.kisayol else { return };
        let istenen = (self.ayar.kisayol && !self.tus_yakala).then(|| self.ayar.kisayol_tus.parse::<HotKey>().ok()).flatten();
        if istenen == self.kayitli {
            return;
        }
        if let Some(h) = self.kayitli.take() {
            let _ = m.unregister(h);
        }
        if let Some(h) = istenen {
            self.kayitli = m.register(h).is_ok().then_some(h);
        }
    }

    /// Dil değişince menü yazıları ve gerekiyorsa yazı tipleri.
    fn yazilari_uygula(&mut self, ctx: &egui::Context) {
        let istenen = self.etkin_ayar().dil.clone();
        dil::sec(&istenen);
        let kod = dil::etkin();
        let dil_listesi_acik = self.gorunum == Gorunum::Ayarlar && self.sekme == Sekme::Genel && self.dil_listesi;
        let cjk = dil_listesi_acik || matches!(kod.as_str(), "ja" | "ko" | "zh-Hans" | "zh-Hant");
        let anahtar = format!("{kod}{cjk}");
        if anahtar != self.yazi_anahtar {
            yazi_tipleri(ctx, &kod, cjk);
            self.yazi_anahtar = anahtar;
        }
        RTL.store(kod == "ar", std::sync::atomic::Ordering::Relaxed);
        if kod != self.etkin_dil {
            self.etkin_dil = kod;
            self.simge_anahtar.clear();
            self.menuyu_guncelle();
        }
    }

    fn simgeyi_guncelle(&mut self) {
        let a = self.etkin_ayar();
        let (deger, ipucu) = match &self.durum {
            Some(d) => (veri::en_dusuk(d, a), veri::ipucu(d, a)),
            None => (None, t("ipucu.yukleniyor")),
        };
        let rgb = veri::renk_rgb(deger, a);
        let anahtar = format!("{deger:?}{rgb:?}{ipucu}");
        if anahtar == self.simge_anahtar {
            return;
        }
        if let Ok(i) = Icon::from_rgba(simge::ciz(deger, rgb, self.font.as_ref()), simge::BOY, simge::BOY) {
            let _ = self.tepsi.set_icon(Some(i));
        }
        let _ = self.tepsi.set_tooltip(Some(ipucu));
        self.simge_anahtar = anahtar;
    }

    fn menuyu_guncelle(&self) {
        self.menu.ac.set_text(t("menu.ac"));
        self.menu.yenile.set_text(t("menu.yenile"));
        self.menu.ayarlar.set_text(t("menu.ayarlar"));
        self.menu.cik.set_text(t("menu.cik"));
        self.menu.oto.set_checked(self.ayar.oto);
        self.menu.oto.set_text(tf("menu.oto", &[("dk", &self.ayar.aralik_dk.to_string())]));
    }

    fn ayari_uygula(&mut self, yeni: Ayar) {
        let yeni_arac = Arac::HEPSI.iter().any(|x| x.secili(&yeni) && !x.secili(&self.ayar));
        self.ayar = yeni;
        self.ayar.duzelt();
        let _ = self.ayar.kaydet();
        *self.paylasilan.lock().unwrap() = self.ayar.clone();
        let _ = self.servis_tx.send(());
        self.menuyu_guncelle();
        self.kisayolu_uygula();
        if yeni_arac {
            self.yenile();
        }
    }

    fn ayarlari_ac(&mut self) {
        self.taslak = Some(self.ayar.clone());
        self.oto_baslat = win::otomatik_baslat();
        self.taslak_oto_baslat = self.oto_baslat;
        self.kurulu = Arac::HEPSI.map(okuyucu::kurulu);
        self.gorunum = Gorunum::Ayarlar;
    }

    fn karta_don(&mut self) {
        if self.tus_yakala {
            self.tus_yakala = false;
            self.kisayolu_uygula();
        }
        self.kisayol_hata = None;
        self.dil_listesi = false;
        self.taslak = None;
        self.gorunum = Gorunum::Kart;
    }

    fn kaydet(&mut self) {
        if let Some(t) = self.taslak.take() {
            self.ayari_uygula(t);
        }
        if self.taslak_oto_baslat != self.oto_baslat && win::otomatik_baslat_ayarla(self.taslak_oto_baslat).is_ok() {
            self.oto_baslat = self.taslak_oto_baslat;
        }
        self.gorunum = Gorunum::Kart;
    }

    fn goster(&mut self, ctx: &egui::Context, gorunum: Gorunum) {
        match gorunum {
            Gorunum::Ayarlar => self.ayarlari_ac(),
            Gorunum::Kart => self.karta_don(),
            Gorunum::Gecmis => {
                self.karta_don();
                self.gorunum = Gorunum::Gecmis;
            }
        }
        self.gorunur = true;
        self.odak_alindi = false;
        self.son_konum = None;
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn gizle(&mut self, ctx: &egui::Context) {
        if !self.gorunur {
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        self.gorunur = false;
        self.gizlendi = Some(Instant::now());
        self.karta_don();
        // kaydedilmeden kapatılan ayarlardaki dil önizlemesi menüde ve ipucunda kalmasın
        self.yazilari_uygula(ctx);
        self.simgeyi_guncelle();
    }

    fn ac_kapa(&mut self, ctx: &egui::Context) {
        if self.gorunur {
            self.gizle(ctx);
        } else if self.gizlendi.is_none_or(|an| an.elapsed() > Duration::from_millis(400)) {
            // simgeye tıklamak kartı önce odak kaybıyla kapatır; o tıklama "kapat" sayılır
            self.goster(ctx, Gorunum::Kart);
        }
    }

    /// Pencereyi görev çubuğunun üstüne, sağ alta yerleştirir (yükseklik içeriğe göre).
    fn konumla(&mut self, ctx: &egui::Context, yukseklik: f32) {
        let ppp = ctx.pixels_per_point();
        let Some((_, _, sag, alt)) = win::calisma_alani() else { return };
        let (sag, alt) = (sag as f32 / ppp, alt as f32 / ppp);
        let x = sag - G - KENAR_BOSLUK;
        let y = alt - yukseklik - KENAR_BOSLUK;
        let anahtar = (x.round() as i32, y.round() as i32, yukseklik.round() as i32);
        if self.son_konum == Some(anahtar) {
            return;
        }
        self.son_konum = Some(anahtar);
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(G, yukseklik)));
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, y)));
    }

    fn azami_yukseklik(&self, ctx: &egui::Context) -> f32 {
        let ppp = ctx.pixels_per_point();
        win::calisma_alani().map_or(800.0, |(_, ust, _, alt)| (alt - ust) as f32 / ppp - 2.0 * KENAR_BOSLUK)
    }
}

// ------------------------------------------------------------------ sağdan sola (Arapça)

static RTL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Etkin dil sağdan sola mı (Arapça). Satırlar aynalanır, metin sağa yaslanır, çubuklar sağdan dolar.
fn rtl() -> bool {
    RTL.load(std::sync::atomic::Ordering::Relaxed)
}

/// `ui.horizontal` gibi bir satır; sağdan sola dilde öğeler sağdan başlar.
fn yatay<R>(ui: &mut egui::Ui, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let yon = if rtl() { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
    let boyut = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(boyut, yon, f).inner
}

/// Satırın karşı ucuna yaslanan kısım (soldan sağa dilde sağ uç, sağdan sola dilde sol uç).
fn uzak<R>(ui: &mut egui::Ui, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let yon = if rtl() { Layout::left_to_right(Align::Center) } else { Layout::right_to_left(Align::Center) };
    ui.with_layout(yon, f).inner
}

/// Kutu içinde baştan hizalı metin (soldan sağa dilde sol, sağdan sola dilde sağ).
fn bastan_yazi(ui: &egui::Ui, r: Rect, bosluk: f32, metin: &str, font: FontId, renk_: Color32) {
    if rtl() {
        ui.painter().text(r.right_center() - Vec2::new(bosluk, 0.0), Align2::RIGHT_CENTER, metin, font, renk_);
    } else {
        ui.painter().text(r.left_center() + Vec2::new(bosluk, 0.0), Align2::LEFT_CENTER, metin, font, renk_);
    }
}

/// Kutunun sonundaki işaret (▾, ✓) için konum.
fn sondaki(r: Rect, bosluk: f32) -> egui::Pos2 {
    if rtl() { r.left_center() + Vec2::new(bosluk, 0.0) } else { r.right_center() - Vec2::new(bosluk, 0.0) }
}

/// Basılan tuş birleşimini global-hotkey metnine çevirir ("Ctrl+Alt+K"). Ctrl ya da Alt gerekir
/// (yalnız F tuşları tek başına olabilir), yoksa yazı yazarken kart açılıp kapanırdı.
fn kisayol_metni(key: Key, m: egui::Modifiers) -> Result<String, String> {
    let ad = key.name();
    let f_tusu = ad.len() > 1 && ad.starts_with('F') && ad[1..].chars().all(|c| c.is_ascii_digit());
    let mut parca = Vec::new();
    if m.ctrl { parca.push("Ctrl"); }
    if m.alt { parca.push("Alt"); }
    if m.shift { parca.push("Shift"); }
    if !(m.ctrl || m.alt || f_tusu) {
        return Err(t("ayar.kisayol.gecersiz"));
    }
    parca.push(ad);
    let metin = parca.join("+");
    metin.parse::<HotKey>().map(|_| metin).map_err(|_| t("ayar.kisayol.gecersiz"))
}

// ------------------------------------------------------------------ küçük bileşenler

fn arac_logolari(arac: Arac) -> &'static [Logo] {
    match arac {
        Arac::Claude => &[Logo::Claude],
        Arac::Codex => &[Logo::OpenAi],
        Arac::Gemini => &[Logo::Gemini],
        Arac::AgyDiger => &[Logo::Claude, Logo::OpenAi],
        Arac::GrokBuild => &[Logo::Grok],
    }
}

impl Uygulama {
    fn logo_kimligi(&self, logo: Logo) -> Vec<egui::TextureId> {
        Logo::HEPSI.iter().position(|x| *x == logo).and_then(|i| self.logolar.get(i)).map(|d| d.id()).into_iter().collect()
    }

    fn logo_kimlikleri(&self, arac: Arac) -> Vec<egui::TextureId> {
        arac_logolari(arac)
            .iter()
            .filter_map(|l| Logo::HEPSI.iter().position(|x| x == l).and_then(|i| self.logolar.get(i)))
            .map(|d| d.id())
            .collect()
    }
}

fn logolari_ciz(ui: &mut egui::Ui, kimlikler: &[egui::TextureId], boyut: f32) {
    for (i, k) in kimlikler.iter().enumerate() {
        if i > 0 {
            ui.add_space(-2.0);
        }
        ui.add(egui::Image::new((*k, Vec2::splat(boyut))));
    }
}

fn ikon_tus(ui: &mut egui::Ui, yazi: &str, boyut: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(26.0, 24.0), Sense::click());
    let h = resp.hovered();
    if h {
        ui.painter().rect_filled(r, 6.0, HOVER);
    }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, yazi, normal(boyut), if h { YAZI } else { SOLUK });
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Başlıktaki geçmiş düğmesi: küçük çizgi grafik işareti.
fn gecmis_tusu(ui: &mut egui::Ui) -> Response {
    let r = ikon_tus(ui, "", 12.0);
    let renk_ = if r.hovered() { YAZI } else { SOLUK };
    let m = r.rect.center();
    let n = [(-6.0, 3.5), (-2.0, -1.0), (1.5, 2.0), (6.0, -4.0)].map(|(x, y)| m + Vec2::new(x, y));
    ui.painter().line(n.to_vec(), Stroke::new(1.5, renk_));
    r
}

/// Kalan yüzdenin zamana göre çizgisi; üstte adlar ve değerler (fare grafikteyse o andaki değerler).
/// Zaman her dilde soldan sağa akar.
fn grafik(ui: &mut egui::Ui, seriler: &[(String, Color32, &[Kesit])], bas: i64, son: i64) {
    let w = ui.available_width();
    let (ust, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    ui.add_space(6.0);
    let (alan, resp) = ui.allocate_exact_size(Vec2::new(w, 64.0), Sense::hover());
    let (alt, _) = ui.allocate_exact_size(Vec2::new(w, 15.0), Sense::hover());
    let x = |z: i64| alan.left() + (z - bas) as f32 / (son - bas) as f32 * alan.width();
    let y = |k: u8| alan.bottom() - k as f32 / 100.0 * alan.height();
    let p = ui.painter();
    for k in [0u8, 50, 100] {
        p.hline(alan.x_range(), y(k), Stroke::new(1.0, BOS));
    }
    let c = p.with_clip_rect(alan.expand(2.5));
    for (_, renk_, kesitler) in seriler {
        for (i, k) in kesitler.iter().enumerate() {
            c.line_segment([egui::pos2(x(k.bas), y(k.kalan)), egui::pos2(x(k.son), y(k.kalan))], Stroke::new(1.8, *renk_));
            let Some(s) = kesitler.get(i + 1) else {
                c.circle_filled(egui::pos2(x(k.son), y(k.kalan)), 2.2, *renk_);
                continue;
            };
            let uclar = [egui::pos2(x(k.son), y(k.kalan)), egui::pos2(x(s.bas), y(s.kalan))];
            if s.bas - k.son <= gecmis::BOSLUK_SN {
                c.line_segment(uclar, Stroke::new(1.8, *renk_));
            } else {
                // arada okuma yok: değer bilinmiyor, yalnız soluk kesik çizgiyle bağla
                c.extend(egui::Shape::dashed_line(&uclar, Stroke::new(1.0, renk_.gamma_multiply(0.45)), 3.0, 3.0));
                c.circle_filled(uclar[0], 1.6, *renk_);
                c.circle_filled(uclar[1], 1.6, *renk_);
            }
        }
    }
    let bicim = |z: i64| {
        let b = if son - bas > 2 * 86400 { "%d.%m" } else { "%H:%M" };
        chrono::DateTime::from_timestamp(z, 0).map_or(String::new(), |d| d.with_timezone(&chrono::Local).format(b).to_string())
    };
    // fare altındaki an; saati eksen yazılarının yerine geçer
    let an = resp.hover_pos().map(|f| bas + ((f.x - alan.left()) / alan.width() * (son - bas) as f32) as i64);
    if let Some(z) = an {
        p.vline(x(z), alan.y_range(), Stroke::new(1.0, SOLUK));
        let yazi = chrono::DateTime::from_timestamp(z, 0)
            .map_or(String::new(), |d| d.with_timezone(&chrono::Local).format("%d.%m %H:%M").to_string());
        let yer = egui::pos2(x(z).clamp(alan.left() + 32.0, alan.right() - 32.0), alt.center().y + 1.0);
        p.text(yer, Align2::CENTER_CENTER, yazi, normal(9.5), YAZI);
    } else {
        for (z, h) in [(bas, Align2::LEFT_CENTER), ((bas + son) / 2, Align2::CENTER_CENTER), (son, Align2::RIGHT_CENTER)] {
            p.text(egui::pos2(x(z), alt.center().y + 1.0), h, bicim(z), normal(9.5), SOLUK);
        }
    }
    let mut bx = if rtl() { ust.right() } else { ust.left() };
    for (ad, renk_, kesitler) in seriler {
        let d = match an {
            Some(z) => gecmis::deger(kesitler, z),
            None => kesitler.last().map(|k| k.kalan),
        };
        let yonlu = if rtl() { -1.0 } else { 1.0 };
        let h = if rtl() { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
        p.circle_filled(egui::pos2(bx + yonlu * 4.0, ust.center().y), 3.0, *renk_);
        let r = p.text(egui::pos2(bx + yonlu * 11.0, ust.center().y), h, ad, normal(10.7), ETIKET);
        let bx2 = if rtl() { r.left() - 5.0 } else { r.right() + 5.0 };
        let r = p.text(egui::pos2(bx2, ust.center().y), h, d.map_or("—".into(), yuzde), kalin(10.7), YAZI);
        bx = if rtl() { r.left() - 12.0 } else { r.right() + 12.0 };
    }
}

fn dugme(ui: &mut egui::Ui, yazi: &str, dolgu: Color32, ustunde: Color32, yazi_rengi: Color32, font: FontId) -> Response {
    let galeri = ui.painter().layout_no_wrap(yazi.to_string(), font, yazi_rengi);
    let (r, resp) = ui.allocate_exact_size(galeri.size() + Vec2::new(30.0, 12.0), Sense::click());
    ui.painter().rect_filled(r, 7.0, if resp.hovered() { ustunde } else { dolgu });
    ui.painter().galley(r.center() - galeri.size() / 2.0, galeri, yazi_rengi);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn nokta(ui: &mut egui::Ui, r: Color32) {
    let (alan, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), Sense::hover());
    ui.painter().circle_filled(alan.center(), 4.0, r);
}

fn cubuk(ui: &mut egui::Ui, kalan: u8, r: Color32) {
    let (alan, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
    ui.painter().rect_filled(alan, 3.0, BOS);
    if kalan > 0 {
        let w = (alan.width() * kalan as f32 / 100.0).max(6.0);
        let x = if rtl() { alan.right() - w } else { alan.left() };
        ui.painter().rect_filled(Rect::from_min_size(egui::pos2(x, alan.top()), Vec2::new(w, 6.0)), 3.0, r);
    }
}

/// Yan yana seçenekler; `satir_genisligi` verilirse satıra sığmayanlar alt satıra geçer.
fn secmeli<T: PartialEq + Copy>(ui: &mut egui::Ui, deger: &mut T, secenekler: &[(T, String)], etkin: bool) {
    Frame::new().fill(KENAR).corner_radius(8).inner_margin(Margin::same(2)).show(ui, |ui| {
        let yon = if rtl() { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
        // yükseklik tek satırdan başlar; with_layout bütün boş yüksekliği kaplıyordu
        let boyut = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(boyut, yon.with_main_wrap(true), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            for (d, yazi) in secenekler {
                let sec = *deger == *d;
                let yazi_rengi = if !etkin { SOLUK } else if sec { YAZI } else { ETIKET };
                let galeri = ui.painter().layout_no_wrap(yazi.clone(), if sec { kalin(12.0) } else { normal(12.0) }, yazi_rengi);
                let (r, resp) = ui.allocate_exact_size(galeri.size() + Vec2::new(20.0, 10.0), Sense::click());
                let dolgu = if sec && etkin {
                    SECILI
                } else if sec || (resp.hovered() && etkin) {
                    HOVER
                } else {
                    KART
                };
                ui.painter().rect_filled(r, 6.0, dolgu);
                ui.painter().galley(r.center() - galeri.size() / 2.0, galeri, yazi_rengi);
                if etkin && resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    *deger = *d;
                }
            }
        });
    });
}

fn kutu(ui: &mut egui::Ui, acik: &mut bool, yazi: &str, not_: Option<&str>, logolar: &[egui::TextureId]) -> bool {
    kutu_e(ui, acik, yazi, not_, logolar, true)
}

/// `etkin` false ise kutu soluk görünür ve tıklanamaz (ör. bilgisayarda kurulu olmayan araç).
fn kutu_e(ui: &mut egui::Ui, acik: &mut bool, yazi: &str, not_: Option<&str>, logolar: &[egui::TextureId], etkin: bool) -> bool {
    let mut degisti = false;
    yatay(ui, |ui| {
        let (r, r1) = ui.allocate_exact_size(Vec2::new(16.0, 20.0), Sense::click());
        ui.add_space(4.0);
        if !logolar.is_empty() {
            ui.add_space(2.0);
            logolari_ciz(ui, logolar, 14.0);
            ui.add_space(2.0);
        }
        let r2 = ui.add(egui::Label::new(RichText::new(yazi).font(normal(12.0)).color(if etkin { YAZI } else { SOLUK })).sense(Sense::click()));
        if let Some(n) = not_ {
            ui.add(egui::Label::new(RichText::new(n).font(normal(10.7)).color(if etkin { SOLUK } else { SARI })).truncate());
        }
        if etkin && (r1.clicked() || r2.clicked()) {
            *acik = !*acik;
            degisti = true;
        }
        let imlec = if etkin { CursorIcon::PointingHand } else { CursorIcon::NotAllowed };
        r1.on_hover_cursor(imlec);
        r2.on_hover_cursor(imlec);
        let r = Rect::from_center_size(r.center(), Vec2::splat(16.0));
        let p = ui.painter();
        if !etkin {
            p.rect_filled(r, 4.0, BOS);
            p.rect_stroke(r, 4.0, Stroke::new(1.0, KENAR), StrokeKind::Inside);
        } else if *acik {
            p.rect_filled(r, 4.0, YESIL);
            let k = Stroke::new(2.0, Color32::WHITE);
            let a = egui::pos2(r.left() + 3.8, r.center().y + 0.2);
            let b = egui::pos2(r.left() + 6.8, r.bottom() - 4.2);
            let c = egui::pos2(r.right() - 3.6, r.top() + 4.4);
            p.line_segment([a, b], k);
            p.line_segment([b, c], k);
        } else {
            p.rect_stroke(r, 4.0, Stroke::new(1.5, SOLUK), StrokeKind::Inside);
        }
    });
    ui.add_space(4.0);
    degisti
}

/// −/+ ile 5'er adım değişen yüzde; dönen değer adım farkıdır.
fn adimlayici(ui: &mut egui::Ui, nokta_rengi: Color32, yazi: &str, deger: u8) -> i32 {
    let mut fark = 0;
    yatay(ui, |ui| {
        nokta(ui, nokta_rengi);
        let (r, _) = ui.allocate_exact_size(Vec2::new(150.0, 26.0), Sense::hover());
        bastan_yazi(ui, r, 4.0, yazi, normal(12.0), ETIKET);
        Frame::new().fill(KENAR).corner_radius(8).inner_margin(Margin::same(2)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let tus = |ui: &mut egui::Ui, yazi: &str| {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(28.0, 22.0), Sense::click());
                    ui.painter().rect_filled(r, 6.0, if resp.hovered() { HOVER } else { KART });
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, yazi, normal(14.0), YAZI);
                    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
                };
                if tus(ui, "−") {
                    fark = -5;
                }
                let (r, _) = ui.allocate_exact_size(Vec2::new(48.0, 22.0), Sense::hover());
                ui.painter().rect_filled(r, 6.0, KART);
                ui.painter().text(r.center(), Align2::CENTER_CENTER, yuzde(deger), kalin(12.0), YAZI);
                if tus(ui, "+") {
                    fark = 5;
                }
            });
        });
    });
    ui.add_space(4.0);
    fark
}

/// Satıra sığmayan metin. Arapça metinde egui satırları ters sırada dizdiği için kelimeler burada
/// mantıksal sırayla satırlara bölünür ve her satır ayrı çizilir.
fn sarili(ui: &mut egui::Ui, metin: &str, font: FontId, renk_: Color32) {
    let rtl = metin.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
    if !rtl {
        ui.add(egui::Label::new(RichText::new(metin).font(font).color(renk_)).wrap());
        return;
    }
    let genislik = ui.available_width();
    let olc = |ui: &egui::Ui, s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), renk_).size().x;
    let mut satir = String::new();
    for kelime in metin.split_whitespace() {
        let aday = if satir.is_empty() { kelime.to_string() } else { format!("{satir} {kelime}") };
        if !satir.is_empty() && olc(ui, &aday) > genislik {
            ui.label(RichText::new(std::mem::take(&mut satir)).font(font.clone()).color(renk_));
            satir = kelime.to_string();
        } else {
            satir = aday;
        }
    }
    if !satir.is_empty() {
        ui.label(RichText::new(satir).font(font).color(renk_));
    }
}

fn bolum(ui: &mut egui::Ui, baslik: &str, aciklama: Option<&str>) {
    ui.add_space(14.0);
    ui.label(RichText::new(baslik).font(kalin(13.3)).color(YAZI));
    if let Some(a) = aciklama {
        ui.add_space(2.0);
        sarili(ui, &a, normal(10.7), SOLUK);
    }
    ui.add_space(8.0);
}

/// Sekme çubuğu: seçili sekmenin altı çizili.
fn sekmeler(ui: &mut egui::Ui, secili: &mut Sekme) {
    let liste = [
        (Sekme::Genel, t("sekme.genel")),
        (Sekme::Gorunum, t("sekme.gorunum")),
        (Sekme::Araclar, t("sekme.araclar")),
        (Sekme::Hakkinda, t("sekme.hakkinda")),
    ];
    let w = ui.available_width() / liste.len() as f32;
    yatay(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (s, yazi) in liste {
            let sec = *secili == s;
            let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
            if resp.hovered() && !sec {
                ui.painter().rect_filled(r.shrink(2.0), 6.0, HOVER);
            }
            let renk_ = if sec { YAZI } else { SOLUK };
            let galeri = ui.painter().layout_no_wrap(yazi, if sec { kalin(12.0) } else { normal(12.0) }, renk_);
            // uzun çevirilerde sekmeye sığdır
            let olcek = (w - 6.0) / galeri.size().x;
            if olcek < 1.0 {
                ui.painter().text(r.center(), Align2::CENTER_CENTER, galeri.text(), normal(12.0 * olcek.max(0.7)), renk_);
            } else {
                ui.painter().galley(r.center() - galeri.size() / 2.0, galeri, renk_);
            }
            let alt = Rect::from_min_max(egui::pos2(r.left() + 8.0, r.bottom() - 2.0), egui::pos2(r.right() - 8.0, r.bottom()));
            ui.painter().rect_filled(alt, 1.0, if sec { YESIL } else { KENAR });
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *secili = s;
            }
        }
    });
}

// ------------------------------------------------------------------ görünümler

impl Uygulama {
    fn baslik(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut eylem = None;
        yatay(ui, |ui| {
            ui.set_height(26.0);
            if self.gorunum != Gorunum::Kart {
                if ikon_tus(ui, if rtl() { "→" } else { "←" }, 14.0).clicked() {
                    eylem = Some("geri");
                }
                let ad = if self.gorunum == Gorunum::Ayarlar { t("baslik.ayarlar") } else { t("baslik.gecmis") };
                ui.label(RichText::new(ad).font(kalin(14.7)).color(YAZI));
            } else {
                ui.add_space(2.0);
                ui.label(RichText::new(t("baslik.kart")).font(kalin(14.7)).color(YAZI));
            }
            uzak(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if ikon_tus(ui, "✕", 12.5).clicked() {
                    eylem = Some("kapat");
                }
                if self.gorunum == Gorunum::Kart {
                    if self.yenileniyor {
                        ui.label(RichText::new(t("durum.yenileniyor")).font(normal(10.7)).color(SOLUK));
                    } else if ikon_tus(ui, "⟳", 15.0).on_hover_text(t("tus.yenile")).clicked() {
                        eylem = Some("yenile");
                    }
                    if ikon_tus(ui, "⚙", 14.0).on_hover_text(t("tus.ayarlar")).clicked() {
                        eylem = Some("ayarlar");
                    }
                    if gecmis_tusu(ui).on_hover_text(t("baslik.gecmis")).clicked() {
                        eylem = Some("gecmis");
                    }
                }
            });
        });
        match eylem {
            Some("geri") => self.karta_don(),
            Some("kapat") => self.gizle(ctx),
            Some("yenile") => self.yenile(),
            Some("ayarlar") => self.ayarlari_ac(),
            Some("gecmis") => self.gorunum = Gorunum::Gecmis,
            _ => {}
        }
    }

    fn arac_karti(&self, ui: &mut egui::Ui, arac: Arac, sonuc: &veri::Sonuc, sorun: Option<&String>) {
        let a = &self.ayar;
        let pencereler: &[Pencere] = sonuc.as_ref().map_or(&[], |p| p.as_slice());
        let satirlar = veri::gorunen(pencereler, a);
        let durum_k = veri::oncelikli(pencereler, a);
        let durum_rengi = renk(durum_k, a);
        let kenar = if durum_k.is_some_and(|k| k <= a.yesil) { karistir(KENAR, durum_rengi, 0.35) } else { KENAR };
        Frame::new()
            .fill(KART)
            .stroke(Stroke::new(1.0, kenar))
            .corner_radius(10)
            .inner_margin(Margin { left: 14, right: 14, top: 9, bottom: 11 })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                yatay(ui, |ui| {
                    nokta(ui, durum_rengi);
                    ui.add_space(4.0);
                    logolari_ciz(ui, &self.logo_kimlikleri(arac), 15.0);
                    ui.add_space(2.0);
                    ui.label(RichText::new(arac.ad()).font(kalin(13.3)).color(YAZI));
                    if let Some(k) = arac.kaynak() {
                        ui.add_space(2.0);
                        logolari_ciz(ui, &self.logo_kimligi(Logo::Antigravity), 11.0);
                        ui.label(RichText::new(k).font(normal(10.7)).color(SOLUK));
                    }
                    if let Some(k) = durum_k.filter(|k| *k <= a.yesil) {
                        uzak(ui, |ui| {
                            let s = if k <= a.sari { t("durum.kritik") } else { t("durum.azaliyor") };
                            ui.label(RichText::new(s).font(kalin(10.7)).color(durum_rengi));
                        });
                    }
                });
                if let Some(s) = sorun {
                    ui.add_space(4.0);
                    sarili(ui, &format!("⚠  {}", tf("servis.sorun", &[("aciklama", s)])), normal(10.7), SARI);
                }
                ui.add_space(8.0);
                match sonuc {
                    Err(h) => {
                        let h: String = h.chars().take(90).collect();
                        sarili(ui, &tf("durum.okunamadi", &[("hata", &h)]), normal(12.0), HATA);
                    }
                    Ok(_) if satirlar.is_empty() => {
                        ui.label(RichText::new(t("durum.limit_yok")).font(normal(12.0)).color(SOLUK));
                    }
                    Ok(_) => {
                        for (i, x) in satirlar.iter().enumerate() {
                            let r = renk(Some(x.kalan), a);
                            yatay(ui, |ui| {
                                ui.label(RichText::new(x.etiket()).font(normal(12.0)).color(ETIKET));
                                let s = veri::sure_metni(x.sifirlanma);
                                if !s.is_empty() {
                                    ui.label(RichText::new(format!("·  {s}")).font(normal(10.7)).color(SOLUK));
                                }
                                uzak(ui, |ui| {
                                    ui.label(RichText::new(yuzde(x.kalan)).font(kalin(13.3)).color(r));
                                    if a.tempo {
                                        if let Some(f) = x.tempo() {
                                            let (yazi, renk_) = match f {
                                                f if f > 5 => (tf("tempo.hizli", &[("n", &f.to_string())]), if f > 15 { KIRMIZI } else { SARI }),
                                                f if f < -5 => (tf("tempo.yavas", &[("n", &(-f).to_string())]), YESIL),
                                                _ => (t("tempo.dengede"), SOLUK),
                                            };
                                            ui.add_space(6.0);
                                            ui.label(RichText::new(yazi).font(normal(10.0)).color(renk_)).on_hover_text(t("tempo.ipucu"));
                                        }
                                    }
                                });
                            });
                            ui.add_space(5.0);
                            cubuk(ui, x.kalan, r);
                            if i + 1 < satirlar.len() {
                                ui.add_space(11.0);
                            }
                        }
                    }
                }
            });
        ui.add_space(8.0);
    }

    fn kart(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        let sorunlar = if self.ayar.servis { self.sorunlar.lock().unwrap().clone() } else { BTreeMap::new() };
        match &self.durum {
            None => {
                ui.label(RichText::new(t("durum.yukleniyor")).font(normal(12.0)).color(SOLUK));
                ui.add_space(10.0);
            }
            Some(d) => {
                for (arac, sonuc) in d.araclar.iter().filter(|(x, _)| x.secili(&self.ayar)) {
                    self.arac_karti(ui, *arac, sonuc, sorunlar.get(arac));
                }
            }
        }
        ui.add_space(2.0);
        let mut degistir = false;
        yatay(ui, |ui| {
            let (yazi, r) = if self.ayar.oto {
                (format!("●  {}", tf("alt.oto_acik", &[("dk", &self.ayar.aralik_dk.to_string())])), YESIL)
            } else {
                (format!("○  {}", t("alt.oto_kapali")), SOLUK)
            };
            if dugme(ui, &yazi, ARKA, HOVER, r, kalin(10.7)).clicked() {
                degistir = true;
            }
            uzak(ui, |ui| {
                let z = self.durum.as_ref().map_or("—".to_string(), |d| d.zaman.format("%H:%M").to_string());
                ui.label(RichText::new(tf("alt.son", &[("saat", &z)])).font(normal(10.7)).color(SOLUK));
            });
        });
        if degistir {
            let mut a = self.ayar.clone();
            a.oto = !a.oto;
            self.ayari_uygula(a);
        }
    }

    fn gecmis_gorunumu(&mut self, ui: &mut egui::Ui, azami: f32) {
        ui.add_space(10.0);
        let s = [(24i64, t("gecmis.24saat")), (168, t("gecmis.7gun"))];
        secmeli(ui, &mut self.gecmis_saat, &s, true);
        ui.add_space(10.0);
        let son = chrono::Local::now().timestamp();
        let bas = son - self.gecmis_saat * 3600;
        let g = self.gecmis.lock().unwrap().clone();
        let mut cizilen = 0;
        egui::ScrollArea::vertical().max_height(azami).auto_shrink([false, true]).show(ui, |ui| {
            for arac in Arac::HEPSI.into_iter().filter(|x| x.secili(&self.ayar)) {
                let (pencereler, kayit) = g.arac(arac);
                // karttaki satırların aynısı, aynı sırayla
                let seriler: Vec<(String, Color32, &[Kesit])> = veri::gorunen(&pencereler, &self.ayar)
                    .into_iter()
                    .filter_map(|p| pencereler.iter().position(|x| std::ptr::eq(x, p)).map(|i| (p.etiket(), kayit[i])))
                    .filter(|(_, k)| k.kesitler.last().is_some_and(|x| x.son >= bas))
                    .zip(SERI_RENK)
                    .map(|((ad, k), r)| (ad, r, k.kesitler.as_slice()))
                    .collect();
                if seriler.is_empty() {
                    continue;
                }
                cizilen += 1;
                Frame::new().fill(KART).stroke(Stroke::new(1.0, KENAR)).corner_radius(10).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    yatay(ui, |ui| {
                        logolari_ciz(ui, &self.logo_kimlikleri(arac), 15.0);
                        ui.add_space(2.0);
                        ui.label(RichText::new(arac.ad()).font(kalin(13.3)).color(YAZI));
                    });
                    ui.add_space(4.0);
                    grafik(ui, &seriler, bas, son);
                });
                ui.add_space(8.0);
            }
            if cizilen == 0 {
                sarili(ui, &t("gecmis.bos"), normal(12.0), SOLUK);
                ui.add_space(8.0);
            }
        });
        if !self.ayar.oto {
            sarili(ui, &t("gecmis.oto_kapali"), normal(10.7), SARI);
            ui.add_space(3.0);
        }
        sarili(ui, &t("gecmis.not"), normal(10.7), SOLUK);
    }

    fn onizleme_dokulari(&mut self, ctx: &egui::Context) -> Vec<egui::TextureHandle> {
        let a = self.etkin_ayar().clone();
        let anahtar = (a.yesil, a.sari);
        if let Some((k, d)) = &self.onizleme {
            if *k == anahtar {
                return d.clone();
            }
        }
        let d: Vec<_> = [85u8, 45, 25, 10]
            .iter()
            .map(|&v| {
                let px = simge::ciz(Some(v), veri::renk_rgb(Some(v), &a), self.font.as_ref());
                let img = egui::ColorImage::from_rgba_unmultiplied([simge::BOY as usize; 2], &px);
                ctx.load_texture(format!("onizleme{v}"), img, egui::TextureOptions::LINEAR)
            })
            .collect();
        self.onizleme = Some((anahtar, d.clone()));
        d
    }

    fn sekme_genel(&mut self, ui: &mut egui::Ui, t_: &mut Ayar, oto_baslat: &mut bool) {
        bolum(ui, &t("ayar.dil"), None);
        // açılır liste: tıklayınca kaydırılabilir liste açılır, seçince kapanır
        let mut secenekler: Vec<(&str, String)> = vec![("sistem", t("ayar.dil.sistem"))];
        secenekler.extend(dil::DILLER.iter().map(|(k, ad)| (*k, ad.to_string())));
        let secili_ad = secenekler.iter().find(|(k, _)| *k == t_.dil).map_or_else(|| t("ayar.dil.sistem"), |(_, a)| a.clone());
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
        let acik = self.dil_listesi;
        ui.painter().rect_filled(r, 7.0, if resp.hovered() || acik { HOVER } else { KART });
        ui.painter().rect_stroke(r, 7.0, Stroke::new(1.0, if acik { YESIL } else { KENAR }), StrokeKind::Inside);
        bastan_yazi(ui, r, 12.0, &secili_ad, normal(12.5), YAZI);
        ui.painter().text(sondaki(r, 14.0), Align2::CENTER_CENTER, if acik { "▴" } else { "▾" }, normal(12.0), SOLUK);
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.dil_listesi = !acik;
        }
        if self.dil_listesi {
            ui.add_space(4.0);
            Frame::new().fill(KART).stroke(Stroke::new(1.0, KENAR)).corner_radius(7).inner_margin(Margin::same(4)).show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("dil_listesi").max_height(190.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (kod, ad) in &secenekler {
                        let sec = *kod == t_.dil;
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                        if sec || resp.hovered() {
                            ui.painter().rect_filled(r, 5.0, if sec { SECILI } else { HOVER });
                        }
                        bastan_yazi(ui, r, 10.0, ad, if sec { kalin(12.0) } else { normal(12.0) }, if sec { YAZI } else { ETIKET });
                        if sec {
                            ui.painter().text(sondaki(r, 12.0), Align2::CENTER_CENTER, "✓", normal(12.0), YESIL);
                        }
                        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            t_.dil = kod.to_string();
                            self.dil_listesi = false;
                        }
                    }
                });
            });
        }

        bolum(ui, &t("ayar.oto"), None);
        kutu(ui, &mut t_.oto, &t("ayar.oto.kutu"), None, &[]);
        ui.add_space(2.0);
        yatay(ui, |ui| {
            ui.label(RichText::new(t("ayar.oto.her")).font(normal(12.0)).color(if t_.oto { ETIKET } else { SOLUK }));
            ui.add_space(4.0);
            let s: Vec<(u32, String)> = ARALIKLAR.iter().map(|d| (*d, tf("ayar.dk", &[("dk", &d.to_string())]))).collect();
            let etkin = t_.oto;
            secmeli(ui, &mut t_.aralik_dk, &s, etkin);
        });

        bolum(ui, &t("ayar.baslangic"), None);
        kutu(ui, oto_baslat, &t("ayar.baslangic.kutu"), None, &[]);
        bolum(ui, &t("ayar.kisayol"), None);
        let tus_metni = t_.kisayol_tus.clone();
        kutu(ui, &mut t_.kisayol, &tf("ayar.kisayol.kutu", &[("tus", &tus_metni)]), None, &[]);
        ui.add_space(2.0);
        self.kisayol_secici(ui, t_);
    }

    /// Kısayol kutusu ve "Değiştir": tıklayınca basılan tuş birleşimi yeni kısayol olur.
    fn kisayol_secici(&mut self, ui: &mut egui::Ui, t_: &mut Ayar) {
        if self.tus_yakala {
            let olaylar = ui.input(|i| i.events.clone());
            for o in olaylar {
                let egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } = o else { continue };
                if key == Key::Escape && !modifiers.any() {
                    self.tus_yakala = false;
                    self.kisayolu_uygula();
                    break;
                }
                match kisayol_metni(key, modifiers) {
                    Err(h) => self.kisayol_hata = Some(h),
                    Ok(metin) => {
                        // başka uygulama bu birleşimi tutuyorsa şimdi söyle (kaydedince sessizce çalışmasın)
                        let hk: HotKey = metin.parse().expect("kisayol_metni geçerli üretir");
                        let bos = match &self.kisayol {
                            Some(m) => m.register(hk).map(|_| { let _ = m.unregister(hk); }).is_ok(),
                            None => true,
                        };
                        if bos {
                            t_.kisayol_tus = metin;
                            t_.kisayol = true;
                            self.kisayol_hata = None;
                            self.tus_yakala = false;
                            self.kisayolu_uygula();
                        } else {
                            self.kisayol_hata = Some(t("ayar.kisayol.kullanimda"));
                        }
                    }
                }
                break;
            }
            ui.ctx().request_repaint();
        }
        yatay(ui, |ui| {
            ui.add_space(22.0);
            let yazi = if self.tus_yakala { t("ayar.kisayol.bekle") } else { t_.kisayol_tus.clone() };
            let font = if self.tus_yakala { normal(11.5) } else { kalin(12.0) };
            let galeri = ui.painter().layout_no_wrap(yazi, font, if self.tus_yakala { YESIL } else { YAZI });
            let (r, _) = ui.allocate_exact_size(galeri.size() + Vec2::new(24.0, 12.0), Sense::hover());
            ui.painter().rect_filled(r, 6.0, KART);
            ui.painter().rect_stroke(r, 6.0, Stroke::new(1.0, if self.tus_yakala { YESIL } else { KENAR }), StrokeKind::Inside);
            ui.painter().galley(r.center() - galeri.size() / 2.0, galeri, YAZI);
            ui.add_space(6.0);
            let (dugme_yazi, renk_) = if self.tus_yakala { (t("tus.vazgec"), SOLUK) } else { (t("ayar.kisayol.degistir"), YAZI) };
            if dugme(ui, &dugme_yazi, KART, HOVER, renk_, normal(11.5)).clicked() {
                self.tus_yakala = !self.tus_yakala;
                self.kisayol_hata = None;
                // beklerken eski kısayol kayıtlı kalırsa ona basmak kartı kapatırdı
                self.kisayolu_uygula();
            }
            if t_.kisayol_tus != crate::ayar::VARSAYILAN_KISAYOL && !self.tus_yakala {
                ui.add_space(4.0);
                let r = ui.add(egui::Label::new(RichText::new("↺").font(normal(13.0)).color(SOLUK)).sense(Sense::click()));
                if r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::ayar::VARSAYILAN_KISAYOL).clicked() {
                    t_.kisayol_tus = crate::ayar::VARSAYILAN_KISAYOL.into();
                }
            }
        });
        if let Some(h) = &self.kisayol_hata {
            ui.add_space(4.0);
            sarili(ui, h, normal(10.7), SARI);
        }
    }

    fn sekme_gorunum(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, t_: &mut Ayar) {
        let dokular = self.onizleme_dokulari(ctx);
        bolum(ui, &t("ayar.oncelik"), Some(&t("ayar.oncelik.aciklama")));
        let s = [
            (Oncelik::BesSaat, t("ayar.oncelik.5saat")),
            (Oncelik::Hafta, t("ayar.oncelik.hafta")),
            (Oncelik::EnDusuk, t("ayar.oncelik.endusuk")),
        ];
        secmeli(ui, &mut t_.oncelik, &s, true);

        bolum(ui, &t("ayar.goster"), None);
        let s = [
            (Goster::Ikisi, t("ayar.goster.ikisi")),
            (Goster::BesSaat, t("ayar.goster.5saat")),
            (Goster::Hafta, t("ayar.goster.hafta")),
        ];
        secmeli(ui, &mut t_.goster, &s, true);
        ui.add_space(8.0);
        kutu(ui, &mut t_.ek_limitler, &t("ayar.ek"), Some(&t("ayar.ek.not")), &[]);
        kutu(ui, &mut t_.tempo, &t("ayar.tempo"), Some(&t("ayar.tempo.not")), &[]);

        bolum(ui, &t("ayar.esik"), Some(&t("ayar.esik.aciklama")));
        let f = adimlayici(ui, SARI, &t("ayar.esik.sari"), t_.yesil);
        t_.yesil = (t_.yesil as i32 + f).clamp(t_.sari as i32 + 5, 95) as u8;
        let f = adimlayici(ui, KIRMIZI, &t("ayar.esik.kirmizi"), t_.sari);
        t_.sari = (t_.sari as i32 + f).clamp(5, t_.yesil as i32 - 5) as u8;
        ui.add_space(4.0);
        let ozet = tf("ayar.esik.ozet", &[("y", &yuzde(t_.yesil)), ("s1", &yuzde(t_.sari + 1)), ("s", &yuzde(t_.sari))]);
        sarili(ui, &ozet, normal(10.7), SOLUK);
        ui.add_space(8.0);
        yatay(ui, |ui| {
            ui.label(RichText::new(t("ayar.onizleme")).font(normal(10.7)).color(SOLUK));
            ui.add_space(6.0);
            for d in &dokular {
                ui.add(egui::Image::new((d.id(), Vec2::splat(28.0))));
            }
        });
    }

    fn sekme_araclar(&mut self, ui: &mut egui::Ui, t_: &mut Ayar) {
        let kurulu = self.kurulu;
        let arac_logo: Vec<Vec<egui::TextureId>> = Arac::HEPSI.iter().map(|x| self.logo_kimlikleri(*x)).collect();
        bolum(ui, &t("ayar.araclar"), Some(&t("ayar.araclar.aciklama")));
        for (i, arac) in Arac::HEPSI.into_iter().enumerate() {
            if !kurulu[i] {
                arac.sec(t_, false); // kurulu olmayan araç açılamaz
            }
            let mut on = arac.secili(t_);
            let not_ = if !kurulu[i] {
                Some(t("ayar.bulunamadi"))
            } else if arac == Arac::GrokBuild {
                Some(t("ayar.grok.not"))
            } else {
                arac.kaynak().map(|k| format!("({k})"))
            };
            if kutu_e(ui, &mut on, arac.ad(), not_.as_deref(), &arac_logo[i], kurulu[i]) {
                let acik_sayisi = Arac::HEPSI.iter().filter(|x| x.secili(t_)).count();
                if on || acik_sayisi > 1 {
                    arac.sec(t_, on); // en az biri açık kalmalı
                }
            }
        }
        bolum(ui, &t("ayar.servis"), None);
        kutu(ui, &mut t_.servis, &t("ayar.servis"), Some(&t("ayar.servis.not")), &[]);
    }

    fn sekme_hakkinda(&mut self, ui: &mut egui::Ui) {
        ui.add_space(14.0);
        yatay(ui, |ui| {
            ui.label(RichText::new(t("uygulama.ad")).font(kalin(14.0)).color(YAZI));
            ui.label(RichText::new(tf("hakkinda.surum", &[("v", env!("CARGO_PKG_VERSION"))])).font(normal(11.0)).color(SOLUK));
        });
        ui.add_space(8.0);
        sarili(ui, &t("hakkinda.aciklama"), normal(12.0), ETIKET);
        ui.add_space(10.0);
        sarili(ui, &dil::sekillendir(&format!("{} Grok: Lobe Icons (MIT).", dil::ham("hakkinda.tesekkur"))), normal(10.7), SOLUK);
        ui.add_space(6.0);
    }

    fn ayarlar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, azami: f32) {
        ui.add_space(6.0);
        let mut sekme = self.sekme;
        sekmeler(ui, &mut sekme);
        self.sekme = sekme;
        let mut oto_baslat = self.taslak_oto_baslat;
        let Some(mut t_) = self.taslak.clone() else { return };
        egui::ScrollArea::vertical().max_height(azami).auto_shrink([false, true]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            match self.sekme {
                Sekme::Genel => self.sekme_genel(ui, &mut t_, &mut oto_baslat),
                Sekme::Gorunum => self.sekme_gorunum(ui, ctx, &mut t_),
                Sekme::Araclar => self.sekme_araclar(ui, &mut t_),
                Sekme::Hakkinda => self.sekme_hakkinda(ui),
            }
            ui.add_space(4.0);
        });
        self.taslak = Some(t_);
        self.taslak_oto_baslat = oto_baslat;

        ui.add_space(14.0);
        let mut eylem = None;
        yatay(ui, |ui| {
            let r = ui.add(egui::Label::new(RichText::new(t("tus.varsayilan")).font(normal(10.7)).color(SOLUK)).sense(Sense::click()));
            if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                eylem = Some("varsayilan");
            }
            uzak(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if dugme(ui, &t("tus.kaydet"), YESIL, karistir(YESIL, Color32::WHITE, 0.12), Color32::WHITE, kalin(12.0)).clicked() {
                    eylem = Some("kaydet");
                }
                if dugme(ui, &t("tus.vazgec"), KART, HOVER, YAZI, normal(12.0)).clicked() {
                    eylem = Some("vazgec");
                }
            });
        });
        match eylem {
            Some("kaydet") => self.kaydet(),
            Some("vazgec") => self.karta_don(),
            Some("varsayilan") => {
                // dil ve otomatik yenileme kişisel tercih olarak korunur
                let (oto, dil_) = self.taslak.as_ref().map_or((true, "sistem".into()), |t| (t.oto, t.dil.clone()));
                let mut v = Ayar { oto, dil: dil_, ..Ayar::default() };
                // kurulu olmayan araçlar varsayılanda da kapalı (hiçbiri kurulu değilse varsayılan kalsın)
                if self.kurulu.iter().any(|k| *k) {
                    for (i, x) in Arac::HEPSI.into_iter().enumerate() {
                        if !self.kurulu[i] {
                            x.sec(&mut v, false);
                        }
                    }
                }
                self.taslak = Some(v);
            }
            _ => {}
        }
    }
}

impl eframe::App for Uygulama {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(g) = self.baslangic.take() {
            self.goster(ctx, g);
        }
        while let Ok(o) = self.olay_rx.try_recv() {
            match o {
                Olay::Tepsi(TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }) => {
                    self.ac_kapa(ctx)
                }
                Olay::Kisayol => self.ac_kapa(ctx),
                Olay::Menu(m) => {
                    if m.id == *self.menu.ac.id() {
                        self.goster(ctx, Gorunum::Kart);
                    } else if m.id == *self.menu.yenile.id() {
                        self.yenile();
                    } else if m.id == *self.menu.oto.id() {
                        let mut a = self.ayar.clone();
                        a.oto = !a.oto;
                        self.ayari_uygula(a);
                    } else if m.id == *self.menu.ayarlar.id() {
                        self.goster(ctx, Gorunum::Ayarlar);
                    } else if m.id == *self.menu.cik.id() {
                        self.cikiyor = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
                _ => {}
            }
        }
        while let Ok((n, d)) = self.sonuc_rx.try_recv() {
            self.durum = Some(d);
            if n >= self.istek_no {
                self.yenileniyor = false;
            }
        }
        self.yazilari_uygula(ctx);
        self.simgeyi_guncelle();
        if self.gorunur {
            // sıfırlanmaya kalan süre ve tempo yazıları güncel kalsın
            ctx.request_repaint_after(Duration::from_secs(30));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // eframe açılışta pencereyi (saydam ve boş da olsa) görünür bırakıyor; kart kapalıyken gerçekten gizle,
        // yoksa ekranın köşesinde görünmez bir pencere tıklamaları yutar
        if !self.gorunur {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.cikiyor {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.gizle(&ctx);
        }
        // dışarı tıklayınca kapan (pencere bir kez odak aldıktan sonra)
        let odak = ctx.input(|i| i.viewport().focused).unwrap_or(false);
        if self.gorunur {
            if odak {
                self.odak_alindi = true;
            } else if self.odak_alindi {
                self.gizle(&ctx);
            }
        }
        // kısayol beklenirken Esc yalnız beklemeyi iptal eder (ayarlar sekmesinde işlenir)
        if !self.tus_yakala && ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.gorunum != Gorunum::Kart { self.karta_don() } else { self.gizle(&ctx) }
        }
        self.yazilari_uygula(&ctx);

        let azami = self.azami_yukseklik(&ctx);
        let cevap = Frame::new()
            .fill(ARKA)
            .stroke(Stroke::new(1.0, KENAR))
            .corner_radius(12)
            .inner_margin(Margin { left: PAD, right: PAD, top: 12, bottom: 12 })
            .show(ui, |ui| {
                ui.set_width(G - 2.0 * PAD as f32 - 2.0);
                // sağdan sola dilde alt alta gelen öğeler sağa yaslanır
                let hiza = if rtl() { Align::Max } else { Align::Min };
                ui.with_layout(Layout::top_down(hiza), |ui| {
                    self.baslik(ui, &ctx);
                    match self.gorunum {
                        Gorunum::Kart => self.kart(ui),
                        Gorunum::Gecmis => self.gecmis_gorunumu(ui, azami - 110.0),
                        // başlık, sekmeler ve alttaki düğmeler için yer bırak
                        Gorunum::Ayarlar => self.ayarlar(ui, &ctx, azami - 150.0),
                    }
                });
            });
        if self.gorunur {
            let h = cevap.response.rect.height().ceil().min(azami);
            self.konumla(&ctx, h);
        }
        self.simgeyi_guncelle();
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kisayol_metni_cevirisi() {
        let m = |ctrl, alt, shift| egui::Modifiers { ctrl, alt, shift, ..Default::default() };
        assert_eq!(kisayol_metni(Key::U, m(true, false, true)).unwrap(), "Ctrl+Shift+U");
        assert_eq!(kisayol_metni(Key::K, m(true, true, false)).unwrap(), "Ctrl+Alt+K");
        assert_eq!(kisayol_metni(Key::Num7, m(false, true, false)).unwrap(), "Alt+7");
        assert_eq!(kisayol_metni(Key::F9, m(false, false, false)).unwrap(), "F9");
        // değiştirici olmadan harf ya da yalnız Shift kabul edilmez
        assert!(kisayol_metni(Key::A, m(false, false, false)).is_err());
        assert!(kisayol_metni(Key::A, m(false, false, true)).is_err());
        // üretilen metin ayardan geri okunabilmeli
        let mut a = Ayar { kisayol_tus: "Ctrl+Alt+K".into(), ..Ayar::default() };
        a.duzelt();
        assert_eq!(a.kisayol_tus, "Ctrl+Alt+K");
        a.kisayol_tus = "Ctrl+Bozuk".into();
        a.duzelt();
        assert_eq!(a.kisayol_tus, crate::ayar::VARSAYILAN_KISAYOL);
    }
}
