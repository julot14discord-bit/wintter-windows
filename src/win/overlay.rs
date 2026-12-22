//! Fil d'animation : une fenêtre transparente, insensible à la souris, par
//! écran. Il observe les fenêtres ouvertes et fait vivre la neige.

use super::*;
use std::sync::mpsc::Receiver;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use winter::gfx::Surface;
use winter::world::{Event, Monitor, Params, Win, World};
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};

pub enum Cmd {
    Settings { params: Params, eco: bool, hide_fullscreen: bool },
    Santa,
    Train,
    Fireworks(f32),
    Powder(f32, f32, usize),
    Confetti(f32, f32),
    Throw(f32, f32),
    Hide(bool),
    Quit,
}

/// État du bureau partagé avec le fil d'interface.
#[derive(Clone, Default)]
pub struct Scene {
    /// Fenêtres visibles, de la plus proche à la plus lointaine.
    pub wins: Vec<Win>,
    pub monitors: Vec<Monitor>,
}

pub static SCENE: Mutex<Scene> = Mutex::new(Scene { wins: Vec::new(), monitors: Vec::new() });

pub const WM_EVENT: u32 = WM_APP + 2;

pub fn pack(x: i32, y: i32) -> isize {
    ((y as i64) << 32 | (x as u32 as i64)) as isize
}
pub fn unpack(l: isize) -> (i32, i32) {
    (l as i64 as i32, (l as i64 >> 32) as i32)
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}

fn rect(r: &RECT) -> Rect {
    Rect::new(r.left, r.top, r.right, r.bottom)
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn cb(h: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let v = &mut *(l as *mut Vec<Monitor>);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(h, &mut mi) != 0 {
            let (mut dx, mut dy) = (96, 96);
            GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let m = Monitor { rect: rect(&mi.rcMonitor), scale: (dx as f32 / 96.0).clamp(0.75, 4.0), hidden: false };
            if mi.dwFlags & MONITORINFOF_PRIMARY != 0 { v.insert(0, m) } else { v.push(m) }
        }
        1
    }
    let mut v: Vec<Monitor> = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(cb), &mut v as *mut _ as LPARAM) };
    v
}

fn class_of(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, b.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

/// Contour réellement visible (sans l'ombre invisible de Windows 10/11).
fn frame(h: HWND) -> Rect {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        let ok = DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut _ as _, 16) == 0;
        if !ok || r.right <= r.left {
            GetWindowRect(h, &mut r);
        }
        rect(&r)
    }
}

/// Nos fenêtres ont une marge d'ombre, rangée dans GWLP_USERDATA.
fn own_frame(h: HWND) -> Rect {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(h, &mut r);
        let m = GetWindowLongPtrW(h, GWLP_USERDATA) as i32;
        Rect::new(r.left + m, r.top + m, r.right - m, r.bottom - m)
    }
}

#[derive(Clone, Copy)]
struct Seen {
    h: Wnd,
    own: bool,
    win: Win,
}

struct Scan {
    pid: u32,
    out: Vec<Seen>,
    ms: Vec<Monitor>,
}

fn enum_windows(ms: &[Monitor]) -> Vec<Seen> {
    unsafe extern "system" fn cb(h: HWND, l: LPARAM) -> BOOL {
        let s = &mut *(l as *mut Scan);
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return 1;
        }
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let class = class_of(h);
        let own = pid == s.pid;
        if own && class != "WinterPanel" && class != "WinterAdvent" {
            return 1;
        }
        if !own && ex & WS_EX_TRANSPARENT != 0 {
            return 1;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cloaked as *mut _ as _, 4) == 0 && cloaked != 0 {
            return 1;
        }
        let r = if own { own_frame(h) } else { frame(h) };
        if r.is_empty() {
            return 1;
        }
        let id = h as isize;
        let mk = |snow, taskbar| Seen { h: Wnd(id), own, win: Win { id, rect: r, snow, taskbar, active: false } };
        match class.as_str() {
            "Progman" | "WorkerW" => return 1,
            "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => {
                if let Some(m) = s.ms.iter().find(|m| !m.rect.intersect(&r).is_empty()) {
                    let bottom = r.w() > r.h() && r.t > (m.rect.t + m.rect.b) / 2;
                    // Barre masquée automatiquement : le sol est le bas de l'écran.
                    if m.rect.b - r.t >= 8 {
                        s.out.push(mk(bottom, bottom));
                    }
                }
                return 1;
            }
            // Menus et menu Démarrer : ils masquent la neige sans en recevoir.
            "#32768" | "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow" => {
                s.out.push(mk(false, false));
                return 1;
            }
            _ => {}
        }
        if ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 || r.w() < 140 || r.h() < 60 {
            return 1;
        }
        let caption = style & WS_CAPTION == WS_CAPTION;
        if !own && !caption && style & WS_THICKFRAME == 0 && GetWindowTextLengthW(h) == 0 {
            return 1;
        }
        // Une fenêtre collée en haut de l'écran n'a pas de rebord visible.
        let top = s.ms.iter().filter(|m| r.l < m.rect.r && r.r > m.rect.l).any(|m| (r.t - m.rect.t).abs() < 5);
        s.out.push(mk(IsZoomed(h) == 0 && !top, false));
        1
    }
    let mut s = Scan { pid: unsafe { GetCurrentProcessId() }, out: Vec::new(), ms: ms.to_vec() };
    unsafe {
        EnumWindows(Some(cb), &mut s as *mut _ as LPARAM);
        let fg = GetForegroundWindow() as isize;
        for w in &mut s.out {
            w.win.active = w.win.id == fg;
        }
    }
    s.out
}

/// Écrans occupés par une application en plein écran (jeu, vidéo...).
fn mark_fullscreen(ms: &mut [Monitor]) {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || h == GetDesktopWindow() || h == GetShellWindow() {
            return;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == GetCurrentProcessId() || IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return;
        }
        let class = class_of(h);
        if ["Progman", "WorkerW", "Shell_TrayWnd", "Windows.UI.Core.CoreWindow", "XamlExplorerHostIslandWindow", "ForegroundStaging", "MultitaskingViewFrame"].contains(&class.as_str()) {
            return;
        }
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(h, &mut r);
        let r = rect(&r);
        let mut st = 0;
        let d3d = SHQueryUserNotificationState(&mut st) == 0 && st == QUNS_RUNNING_D3D_FULL_SCREEN;
        for m in ms {
            if r.covers(&m.rect) && (d3d || style & WS_CAPTION != WS_CAPTION) {
                m.hidden = true;
            }
        }
    }
}

struct Overlay {
    w: Wnd,
    dib: Dib,
    dirty: Vec<Rect>,
    rect: Rect,
    fresh: bool,
}

/// Minuterie précise, avec repli pour les anciens Windows 10.
struct Pace(HANDLE);

impl Pace {
    fn new() -> Self {
        unsafe {
            let mut t = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
            if t.is_null() {
                t = CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS);
            }
            Pace(t)
        }
    }
    /// Attend la prochaine image, ou un message Windows.
    fn wait(&self, d: Duration) {
        unsafe {
            if self.0.is_null() {
                std::thread::sleep(d);
                return;
            }
            let due = -((d.as_nanos() / 100).max(1) as i64);
            SetWaitableTimer(self.0, &due, 0, None, null(), 0);
            loop {
                let r = MsgWaitForMultipleObjectsEx(1, &self.0, 1000, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                pump();
                if r != WAIT_OBJECT_0 + 1 {
                    break;
                }
            }
        }
    }
}

fn pump() {
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

fn on_battery() -> bool {
    unsafe {
        let mut s: SYSTEM_POWER_STATUS = std::mem::zeroed();
        GetSystemPowerStatus(&mut s) != 0 && s.ACLineStatus == 0
    }
}

pub fn run(rx: Receiver<Cmd>, ui: Wnd, params: Params, mut eco: bool, mut hide_fs: bool) {
    register("WinterSnow", Some(proc), IDC_ARROW, 0);
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos());
    let seed = since as u32 ^ (since >> 32) as u32;
    let mut world = World::new(params, seed);
    let mut overlays: Vec<Overlay> = Vec::new();
    let mut ms: Vec<Monitor> = Vec::new();
    let mut seen: Vec<Seen> = Vec::new();
    let mut hidden = false;
    let pace = Pace::new();
    let mut last = Instant::now();
    let mut next = Instant::now();
    let mut frame_no = 0u64;
    let mut load = 0.0f32;
    let mut fast = 60u64;
    let mut battery = on_battery();
    let trace = std::env::var_os("WINTER_TRACE").is_some();

    loop {
        for c in rx.try_iter() {
            match c {
                Cmd::Settings { params, eco: e, hide_fullscreen } => {
                    world.p = params;
                    eco = e;
                    hide_fs = hide_fullscreen;
                }
                Cmd::Santa => world.call_santa(),
                Cmd::Train => world.call_train(),
                Cmd::Fireworks(s) => world.fireworks(s),
                Cmd::Powder(x, y, n) => world.powder(x, y, n),
                Cmd::Confetti(x, y) => world.confetti(x, y),
                Cmd::Throw(x, y) => world.throw(x, y),
                Cmd::Hide(h) => {
                    hidden = h;
                    for o in &overlays {
                        show(o.w, !h);
                    }
                }
                Cmd::Quit => {
                    for o in &overlays {
                        unsafe { DestroyWindow(o.w.h()) };
                    }
                    return;
                }
            }
        }
        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;

        // Écrans branchés ou débranchés
        if frame_no % 50 == 0 {
            let found = monitors();
            let same = found.len() == ms.len() && found.iter().zip(&ms).all(|(a, b)| a.rect == b.rect && a.scale == b.scale);
            if !same && !found.is_empty() {
                for o in overlays.drain(..) {
                    unsafe { DestroyWindow(o.w.h()) };
                }
                for m in &found {
                    if let Some(dib) = Dib::new(m.rect.w(), m.rect.h()) {
                        let w = layered("WinterSnow", "Neige", GHOST);
                        overlays.push(Overlay { w, dib, dirty: Vec::new(), rect: m.rect, fresh: true });
                        if !hidden {
                            show(w, true);
                        }
                    }
                }
                ms = found;
            }
            for o in &overlays {
                topmost(o.w);
            }
            battery = on_battery();
        }
        // Fenêtres : liste complète régulièrement, position à chaque image
        if frame_no % 3 == 0 {
            seen = enum_windows(&ms);
            for m in &mut ms {
                m.hidden = false;
            }
            if hide_fs {
                mark_fullscreen(&mut ms);
            }
        } else {
            seen.retain_mut(|s| unsafe {
                if IsWindow(s.h.h()) == 0 || IsWindowVisible(s.h.h()) == 0 || IsIconic(s.h.h()) != 0 {
                    return false;
                }
                s.win.rect = if s.own { own_frame(s.h.h()) } else { frame(s.h.h()) };
                true
            });
        }
        world.set_monitors(&ms);
        let wins: Vec<Win> = seen.iter().map(|s| s.win).collect();
        world.set_windows(&wins, dt);
        if let Ok(mut s) = SCENE.lock() {
            if s.wins != wins {
                s.wins = wins;
            }
            if s.monitors != ms {
                s.monitors = ms.clone();
            }
        }
        world.update(dt, cursor_pos());
        for e in world.events.drain(..) {
            let (code, l) = match e {
                Event::SleighStart => (0, 0),
                Event::TrainStart => (1, 0),
                Event::DropGift(x, y) => (2, pack(x, y)),
                Event::Splat => (3, 0),
                Event::Boom => (4, 0),
            };
            unsafe { PostMessageW(ui.h(), WM_EVENT, code, l) };
        }

        if !hidden {
            for (i, o) in overlays.iter_mut().enumerate() {
                let (w, h) = (o.dib.w, o.dib.h);
                let mut s = Surface { px: o.dib.px(), w, h, dirty: &mut o.dirty };
                let r = world.draw(i, &mut s);
                if o.fresh {
                    o.fresh = !o.dib.present(o.w, Some((o.rect.l, o.rect.t)), (w, h), None);
                } else if !r.is_empty() {
                    o.dib.present(o.w, None, (w, h), Some(r));
                }
            }
        }
        frame_no += 1;

        // Cadence : 60 i/s, 30 en mode économe ou sur batterie, et moins si le
        // PC peine, pour ne jamais occuper plus de la moitié d'un cœur.
        let work = now.elapsed().as_secs_f32() * 1000.0;
        load += (work - load) * 0.04;
        let step = |up: f32| [(60, 8.5), (30, 17.0), (20, 25.0)].iter().find(|(_, ms)| load < ms * up).map_or(15, |s| s.0);
        // Marge entre montée et descente, pour ne pas hésiter entre deux.
        fast = fast.clamp(step(0.75), step(1.0));
        if trace && frame_no % 120 == 0 {
            eprintln!("image {frame_no}: {load:.2} ms, flocons {}, particules {}, fenêtres {}", world.count_flakes(), world.count_parts(), seen.len());
        }
        let idle = hidden || ms.iter().all(|m| m.hidden);
        let fps = if idle { 6 } else if eco || battery { fast.min(30) } else { fast };
        next += Duration::from_micros(1_000_000 / fps);
        let t = Instant::now();
        if next < t || next - t > Duration::from_millis(400) {
            next = t + Duration::from_millis(1);
        }
        pace.wait(next - t);
    }
}
