//! Marka logoları: simple-icons (CC0) SVG'leri exe'ye gömülü, marka rengiyle boyanıp resvg ile çizilir.
//! Kaynak: https://cdn.jsdelivr.net/npm/simple-icons/icons/{claude,openai,googlegemini}.svg
//! Lobe Icons (MIT), https://unpkg.com/@lobehub/icons-static-svg/icons/: grok.svg (simple-icons'ta yok),
//! gemini-color.svg (resmi renk geçişli Gemini), antigravity-color.svg (agy kaynağını gösterir)

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Logo {
    Claude,
    OpenAi,
    Gemini,
    Grok,
    Antigravity,
}

impl Logo {
    pub const HEPSI: [Logo; 5] = [Logo::Claude, Logo::OpenAi, Logo::Gemini, Logo::Grok, Logo::Antigravity];

    fn svg(self) -> &'static str {
        match self {
            Logo::Claude => include_str!("../assets/claude.svg"),
            Logo::OpenAi => include_str!("../assets/openai.svg"),
            Logo::Gemini => include_str!("../assets/gemini-color.svg"),
            Logo::Grok => include_str!("../assets/grok.svg"),
            Logo::Antigravity => include_str!("../assets/antigravity-color.svg"),
        }
    }

    /// Marka rengi (OpenAI koyu zeminde beyaz).
    fn renk(self) -> &'static str {
        match self {
            Logo::Claude => "#D97757",
            Logo::OpenAi => "#F3F3F6",
            Logo::Grok => "#F3F3F6",
            // renkli logolar kendi renkleriyle çizilir
            Logo::Gemini | Logo::Antigravity => "",
        }
    }

    /// Kare RGBA (önceden çarpılmış alfa), kenar uzunluğu `px`.
    pub fn ciz(self, px: u32) -> Option<Vec<u8>> {
        // simple-icons yolları dolgu rengi almaz, kök svg'ye verilen fill miras kalır; Lobe Icons currentColor kullanır
        let ham = self.svg();
        let svg = if self.renk().is_empty() {
            ham.to_string()
        } else if ham.contains("currentColor") {
            ham.replace("currentColor", self.renk())
        } else {
            ham.replacen("<svg ", &format!("<svg fill=\"{}\" ", self.renk()), 1)
        };
        let agac = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default(), &resvg::usvg::Resolvers::default()).ok()?;
        let mut tuval = resvg::tiny_skia::Pixmap::new(px, px)?;
        let olcek = px as f32 / agac.size().width().max(agac.size().height());
        resvg::render(&agac, resvg::tiny_skia::Transform::from_scale(olcek, olcek), &mut tuval.as_mut());
        Some(tuval.take())
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn logolar_cizilir() {
        for l in Logo::HEPSI {
            let px = l.ciz(32).expect("logo çizilemedi");
            let dolu = px.chunks(4).filter(|p| p[3] > 0).count();
            assert!(dolu > 50, "{l:?} boş çizildi ({dolu} piksel)");
        }
    }
}
