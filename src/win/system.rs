//! Réglages de Windows que le logiciel modifie puis remet en place :
//! curseurs, fond d'écran, lancement au démarrage.

use super::*;
use std::path::{Path, PathBuf};
use winter::art;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;

pub fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("WinterWindows")
}

/// (année, mois, jour, heure, minute)
pub fn now() -> (i32, u32, u32, u32, u32) {
    unsafe {
        let mut t: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut t);
        (t.wYear as i32, t.wMonth as u32, t.wDay as u32, t.wHour as u32, t.wMinute as u32)
    }
}

// ------------------------------------------------------------------ curseurs

fn cursor(s: &Sprite, hot: (u32, u32)) -> HCURSOR {
    unsafe {
        let Some(mut d) = Dib::new(s.w, s.h) else { return null_mut() };
        // Les curseurs attendent un alpha non prémultiplié.
        for (o, &p) in d.px().iter_mut().zip(&s.px) {
            let a = p >> 24;
            *o = if a == 0 {
                0
            } else {
                let f = |sh: u32| ((((p >> sh) & 255) * 255 + a / 2) / a).min(255) << sh;
                a << 24 | f(16) | f(8) | f(0)
            };
        }
        GdiFlush();
        let stride = ((s.w + 15) / 16 * 2) as usize;
        let mask = vec![0u8; stride * s.h as usize];
        let mono = CreateBitmap(s.w, s.h, 1, 1, mask.as_ptr() as _);
        let info = ICONINFO { fIcon: 0, xHotspot: hot.0, yHotspot: hot.1, hbmMask: mono, hbmColor: d.released() };
        let c = CreateIconIndirect(&info);
        DeleteObject(mono);
        c
    }
}

fn reg_dword(path: &str, name: &str) -> Option<u32> {
    let (p, n) = (wide(path), wide(name));
    let (mut v, mut sz) = (0u32, 4u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, p.as_ptr(), n.as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut _ as _, &mut sz) };
    (r == 0).then_some(v)
}

pub fn snowball_cursor() -> HCURSOR {
    cursor(&art::snowball(30.0), (15, 15))
}

pub fn set_cursors(on: bool) {
    unsafe {
        if !on {
            SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0);
            return;
        }
        // On respecte la taille de pointeur choisie dans les paramètres.
        let base = reg_dword("Control Panel\\Cursors", "CursorBaseSize").unwrap_or(32).clamp(32, 256);
        let px = (base * GetDpiForSystem().max(96) / 96).min(256);
        let k = |v: f32| (v * px as f32 / 32.0) as u32;
        let a = cursor(&art::cursor_arrow(px), (k(0.9), k(0.9)));
        if !a.is_null() {
            SetSystemCursor(a, OCR_NORMAL);
        }
        let h = cursor(&art::cursor_hand(px), (k(10.0), k(1.6)));
        if !h.is_null() {
            SetSystemCursor(h, OCR_HAND);
        }
    }
}

// -------------------------------------------------------------- fond d'écran

fn current_wallpaper() -> String {
    let mut b = [0u16; 1024];
    unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, b.len() as u32, b.as_mut_ptr() as _, 0) };
    let n = b.iter().position(|&c| c == 0).unwrap_or(0);
    String::from_utf16_lossy(&b[..n])
}

fn apply_wallpaper(p: &str) -> bool {
    let w = wide(p);
    unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, w.as_ptr() as _, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) != 0 }
}

fn write_bmp(p: &Path, s: &Sprite) -> std::io::Result<()> {
    let row = (s.w as usize * 3 + 3) & !3;
    let size = row * s.h as usize;
    let mut o = Vec::with_capacity(54 + size);
    o.extend(b"BM");
    o.extend(((54 + size) as u32).to_le_bytes());
    o.extend([0; 4]);
    o.extend(54u32.to_le_bytes());
    o.extend(40u32.to_le_bytes());
    o.extend(s.w.to_le_bytes());
    o.extend(s.h.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(24u16.to_le_bytes());
    o.extend([0; 4]);
    o.extend((size as u32).to_le_bytes());
    o.extend([0; 16]);
    for l in s.px.chunks_exact(s.w as usize).rev() {
        let at = o.len();
        for p in l {
            o.extend(&p.to_le_bytes()[..3]);
        }
        o.resize(at + row, 0);
    }
    std::fs::write(p, o)
}

fn ours() -> PathBuf {
    data_dir().join("fond-noel.bmp")
}

/// Retient le fond actuel. Renvoie `None` si c'est déjà le nôtre.
pub fn backup_wallpaper() -> Option<String> {
    let cur = current_wallpaper();
    if cur.to_lowercase().ends_with("fond-noel.bmp") {
        return None;
    }
    let _ = std::fs::create_dir_all(data_dir());
    // Windows réécrit « TranscodedWallpaper » à chaque changement : sans cette
    // copie, l'image d'origine serait perdue (diaporama, Windows à la une...).
    if let Ok(b) = std::fs::read(&cur) {
        let ext = match b.get(..4) {
            Some([0xff, 0xd8, ..]) => "jpg",
            Some([0x89, b'P', b'N', b'G']) => "png",
            _ => "bmp",
        };
        let dst = data_dir().join(format!("fond-original.{ext}"));
        if std::fs::write(&dst, b).is_ok() && cur.to_lowercase().contains("\\themes\\") {
            return Some(dst.to_string_lossy().into_owned());
        }
    }
    Some(cur)
}

/// Dessine et applique le fond de Noël (à lancer dans un fil séparé).
pub fn christmas_wallpaper(w: i32, h: i32) -> bool {
    let p = ours();
    let _ = std::fs::create_dir_all(data_dir());
    let s = art::wallpaper(w.clamp(640, 5120) as u32, h.clamp(480, 2880) as u32).sprite();
    write_bmp(&p, &s).is_ok() && apply_wallpaper(&p.to_string_lossy())
}

pub fn restore_wallpaper(old: &str) {
    // Si l'utilisateur a choisi un autre fond entre-temps, on n'y touche pas.
    if current_wallpaper().to_lowercase().ends_with("fond-noel.bmp") {
        apply_wallpaper(old);
    }
}

// ---------------------------------------------------------------- démarrage

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "WinterWindows";

pub fn autostart() -> bool {
    let (p, n) = (wide(RUN), wide(NAME));
    unsafe { RegGetValueW(HKEY_CURRENT_USER, p.as_ptr(), n.as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), null_mut()) == 0 }
}

pub fn set_autostart(on: bool) {
    let (p, n) = (wide(RUN), wide(NAME));
    unsafe {
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let v = wide(&format!("\"{}\" --discret", exe.display()));
                RegSetKeyValueW(HKEY_CURRENT_USER, p.as_ptr(), n.as_ptr(), REG_SZ, v.as_ptr() as _, (v.len() * 2) as u32);
            }
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, p.as_ptr(), n.as_ptr());
        }
    }
}
