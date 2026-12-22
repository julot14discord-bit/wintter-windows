//! Tout ce qui parle à Windows.

pub mod audio;
pub mod overlay;
pub mod system;
pub mod ui;

use std::ptr::{null, null_mut};
use winter::gfx::{Rect, Sprite};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// HWND est un pointeur brut : on le transporte entre fils comme un entier.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Wnd(pub isize);

impl Wnd {
    pub fn h(self) -> HWND {
        self.0 as HWND
    }
}

pub fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(null()) }
}

pub fn register(class: &str, proc: WNDPROC, cursor: PCWSTR_, style: WNDCLASS_STYLES) {
    let name = wide(class);
    unsafe {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style,
            lpfnWndProc: proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance(),
            hIcon: LoadIconW(instance(), 1 as _),
            hCursor: LoadCursorW(null_mut(), cursor),
            hbrBackground: GetStockObject(BLACK_BRUSH),
            lpszMenuName: null(),
            lpszClassName: name.as_ptr(),
            hIconSm: LoadIconW(instance(), 1 as _),
        };
        RegisterClassExW(&wc);
    }
}
#[allow(non_camel_case_types)]
pub type PCWSTR_ = *const u16;

/// Fenêtre flottante sans bord, avec transparence par pixel.
pub fn layered(class: &str, title: &str, ex: WINDOW_EX_STYLE) -> Wnd {
    let (c, t) = (wide(class), wide(title));
    unsafe {
        Wnd(CreateWindowExW(WS_EX_LAYERED | ex, c.as_ptr(), t.as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), instance(), null()) as isize)
    }
}

pub const FLOAT: WINDOW_EX_STYLE = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
pub const GHOST: WINDOW_EX_STYLE = FLOAT | WS_EX_TRANSPARENT;

/// Image en mémoire partagée avec GDI (BGRA prémultiplié).
pub struct Dib {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    ptr: *mut u32,
    pub w: i32,
    pub h: i32,
}

impl Dib {
    pub fn new(w: i32, h: i32) -> Option<Dib> {
        let (w, h) = (w.max(1), h.max(1));
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bmp);
            Some(Dib { dc, bmp, old, ptr: bits as *mut u32, w, h })
        }
    }

    pub fn px(&mut self) -> &mut [u32] {
        // La section fait exactement w*h pixels de 32 bits et vit autant que self.
        unsafe { std::slice::from_raw_parts_mut(self.ptr, (self.w * self.h) as usize) }
    }

    /// L'image seule, détachée de son contexte : Windows refuse de copier un
    /// bitmap encore sélectionné ailleurs.
    pub fn released(&self) -> HBITMAP {
        unsafe {
            GdiFlush();
            SelectObject(self.dc, self.old);
        }
        self.bmp
    }

    /// Envoie l'image à une fenêtre transparente.
    pub fn present(&self, w: Wnd, pos: Option<(i32, i32)>, size: (i32, i32), dirty: Option<Rect>) -> bool {
        unsafe {
            GdiFlush();
            let p = pos.map(|(x, y)| POINT { x, y });
            let sz = SIZE { cx: size.0, cy: size.1 };
            let src = POINT { x: 0, y: 0 };
            let bl = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let d = dirty.map(|r| RECT { left: r.l, top: r.t, right: r.r, bottom: r.b });
            let info = UPDATELAYEREDWINDOWINFO {
                cbSize: std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: null_mut(),
                pptDst: p.as_ref().map_or(null(), |p| p),
                psize: &sz,
                hdcSrc: self.dc,
                pptSrc: &src,
                crKey: 0,
                pblend: &bl,
                dwFlags: ULW_ALPHA,
                prcDirty: d.as_ref().map_or(null(), |d| d),
            };
            UpdateLayeredWindowIndirect(w.h(), &info) != 0
        }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}

/// Tampon réutilisé pour afficher des sprites de tailles variées.
#[derive(Default)]
pub struct Scratch(Option<Dib>);

impl Scratch {
    pub fn show(&mut self, w: Wnd, s: &Sprite, x: i32, y: i32) {
        if s.w == 0 || s.h == 0 {
            return;
        }
        let fits = self.0.as_ref().is_some_and(|d| d.w >= s.w && d.h >= s.h);
        if !fits {
            let (cw, ch) = self.0.as_ref().map_or((0, 0), |d| (d.w, d.h));
            self.0 = Dib::new(s.w.max(cw), s.h.max(ch));
        }
        let Some(d) = self.0.as_mut() else { return };
        let dw = d.w as usize;
        for (row, src) in d.px().chunks_exact_mut(dw).zip(s.px.chunks_exact(s.w as usize)) {
            row[..s.w as usize].copy_from_slice(src);
        }
        d.present(w, Some((x, y)), (s.w, s.h), None);
    }
}

pub fn topmost(w: Wnd) {
    unsafe {
        SetWindowPos(w.h(), HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }
}

pub fn show(w: Wnd, on: bool) {
    unsafe {
        ShowWindow(w.h(), if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}

pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}
