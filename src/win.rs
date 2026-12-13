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

/// Bütün alt süreçlerin bağlandığı iş nesnesi (job object). Uygulama kapanınca ya da çökünce Windows
/// tanıtıcıyı kapatır ve `KILL_ON_JOB_CLOSE` sayesinde içindeki bütün süreçler (torunlar dahil) sonlanır;
/// böylece yarıda kalan CLI sorguları arka planda yetim kalmaz.
fn is_nesnesi() -> Option<windows_sys::Win32::Foundation::HANDLE> {
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    static IS: OnceLock<usize> = OnceLock::new();
    let h = *IS.get_or_init(|| unsafe {
        let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if h.is_null() {
            return 0;
        }
        let mut bilgi: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        bilgi.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            h,
            JobObjectExtendedLimitInformation,
            &bilgi as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        h as usize
    });
    (h != 0).then_some(h as windows_sys::Win32::Foundation::HANDLE)
}

/// Başlatılan alt süreci iş nesnesine bağlar (başarısızsa sessizce geçer).
pub fn ise_bagla(cocuk: &std::process::Child) {
    use std::os::windows::io::AsRawHandle;
    if let Some(is) = is_nesnesi() {
        unsafe {
            windows_sys::Win32::System::JobObjects::AssignProcessToJobObject(is, cocuk.as_raw_handle() as _);
        }
    }
}
