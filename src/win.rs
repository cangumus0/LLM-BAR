//! Windows'a özel küçük yardımcılar.
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, RECT};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};

fn genis(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Aynı adla çalışan başka kopya varsa false.
pub fn tek_kopya(ad: &str) -> bool {
    let ad = genis(ad);
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 0, ad.as_ptr());
        !(h.is_null() || GetLastError() == ERROR_ALREADY_EXISTS)
    }
}

/// Görev çubuğu hariç çalışma alanı, fiziksel piksel: (sol, üst, sağ, alt).
pub fn calisma_alani() -> Option<(i32, i32, i32, i32)> {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut RECT as *mut _, 0) };
    (ok != 0).then_some((r.left, r.top, r.right, r.bottom))
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const DEGER: &str = "AI Limitleri";

pub fn otomatik_baslat() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .and_then(|k| k.get_value::<String, _>(DEGER))
        .is_ok()
}

pub fn otomatik_baslat_ayarla(acik: bool) -> std::io::Result<()> {
    let (k, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(RUN)?;
    if acik {
        let exe = std::env::current_exe()?;
        k.set_value(DEGER, &format!("\"{}\"", exe.display()))
    } else {
        match k.delete_value(DEGER) {
            Err(h) if h.kind() != std::io::ErrorKind::NotFound => Err(h),
            _ => Ok(()),
        }
    }
}
