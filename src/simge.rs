//! Görev çubuğu simgesi: yuvarlak köşeli renkli kare + kalan yüzde.
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};

pub const BOY: u32 = 64;

/// Simge yazısı için kalın yazı tipi (Windows'ta varsa Segoe UI Bold).
pub fn yazi_tipi() -> Option<FontVec> {
    let fonts = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
    ["segoeuib.ttf", "arialbd.ttf", "segoeui.ttf"]
        .iter()
        .find_map(|a| std::fs::read(fonts.join(a)).ok().and_then(|b| FontVec::try_from_vec(b).ok()))
}

fn karistir(px: &mut [u8], renk: [u8; 3], alfa: f32) {
    let a = alfa.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let eski_a = px[3] as f32 / 255.0;
    let yeni_a = a + eski_a * (1.0 - a);
    for i in 0..3 {
        let e = px[i] as f32 * eski_a;
        px[i] = ((renk[i] as f32 * a + e * (1.0 - a)) / yeni_a.max(1e-6)).round() as u8;
    }
    px[3] = (yeni_a * 255.0).round() as u8;
}

/// RGBA piksel dizisi (BOY x BOY).
pub fn ciz(deger: Option<u8>, renk: [u8; 3], font: Option<&FontVec>) -> Vec<u8> {
    let b = BOY as f32;
    let r = 14.0f32;
    let mut img = vec![0u8; (BOY * BOY * 4) as usize];
    // yuvarlak köşeli dikdörtgen, kenar yumuşatmalı
    for y in 0..BOY {
        for x in 0..BOY {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let qx = (px - b / 2.0).abs() - (b / 2.0 - r);
            let qy = (py - b / 2.0).abs() - (b / 2.0 - r);
            let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            let i = ((y * BOY + x) * 4) as usize;
            karistir(&mut img[i..i + 4], renk, 0.5 - d);
        }
    }
    let Some(font) = font else { return img };
    let yazi = deger.map_or("?".to_string(), |d| d.to_string());
    // sığan en büyük boyut
    let mut olcek = PxScale::from(44.0);
    for boyut in [46.0, 40.0, 34.0, 30.0, 26.0] {
        olcek = PxScale::from(boyut);
        let sf = font.as_scaled(olcek);
        let genislik: f32 = yazi.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum();
        if genislik <= b - 6.0 {
            break;
        }
    }
    let sf = font.as_scaled(olcek);
    let glifler: Vec<_> = {
        let mut x = 0.0;
        yazi.chars()
            .map(|c| {
                let g = font.glyph_id(c).with_scale_and_position(olcek, ab_glyph::point(x, 0.0));
                x += sf.h_advance(font.glyph_id(c));
                g
            })
            .collect()
    };
    // mürekkep sınırlarına göre ortala
    let ana_hatlar: Vec<_> = glifler.into_iter().filter_map(|g| font.outline_glyph(g)).collect();
    if ana_hatlar.is_empty() {
        return img;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for o in &ana_hatlar {
        let s = o.px_bounds();
        x0 = x0.min(s.min.x);
        y0 = y0.min(s.min.y);
        x1 = x1.max(s.max.x);
        y1 = y1.max(s.max.y);
    }
    let dx = (b - (x1 - x0)) / 2.0 - x0;
    let dy = (b - (y1 - y0)) / 2.0 - y0;
    for o in &ana_hatlar {
        let s = o.px_bounds();
        o.draw(|gx, gy, k| {
            let x = (s.min.x + dx).round() as i32 + gx as i32;
            let y = (s.min.y + dy).round() as i32 + gy as i32;
            if (0..BOY as i32).contains(&x) && (0..BOY as i32).contains(&y) {
                let i = ((y as u32 * BOY + x as u32) * 4) as usize;
                karistir(&mut img[i..i + 4], [255, 255, 255], k);
            }
        });
    }
    img
}
