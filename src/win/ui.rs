//! Fil principal : objets du bureau, panneau de réglages, calendrier,
//! icône de notification, raccourcis clavier.

use super::overlay::{self, unpack, Scene, SCENE, WM_EVENT};
use super::*;
use crate::win::{audio, system};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Sender};
use std::time::Instant;
use winter::art::{self, Countdown, Kind, FRAMES, KINDS, LOOP, PAD_TOP, PAD_X};
use winter::config::{Config, DecorCfg};
use winter::gfx::Rng;
use winter::music::{Sfx, SONGS};
use winter::panel::{self, advent, Flag, Item, Panel, FLAGS};
use winter::words;
use winter::world::{Monitor, Win};
use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, GetCurrentProcessId, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;

const WM_TRAY: u32 = WM_APP + 1;
const WM_SHOW: u32 = WM_APP + 3;
const WM_QUIT_ALL: u32 = WM_APP + 4;
const WM_DECOR_MENU: u32 = WM_APP + 6;

const HK_HIDE: i32 = 1;
const HK_BATTLE: i32 = 2;
const HK_ESC: i32 = 3;

type Key = (Kind, u8, u16, bool, u8);

/// Sprite rogné à sa partie visible.
struct Frame {
    s: Sprite,
    dx: i32,
    dy: i32,
}

fn trim(s: &Sprite) -> Frame {
    let (mut l, mut t, mut r, mut b) = (s.w, s.h, 0, 0);
    for y in 0..s.h {
        let row = &s.px[(y * s.w) as usize..((y + 1) * s.w) as usize];
        if let Some(a) = row.iter().position(|&p| p != 0) {
            let z = row.iter().rposition(|&p| p != 0).unwrap_or(a);
            l = l.min(a as i32);
            r = r.max(z as i32 + 1);
            t = t.min(y);
            b = y + 1;
        }
    }
    if r <= l {
        return Frame { s: Sprite { w: 1, h: 1, px: vec![0] }, dx: 0, dy: 0 };
    }
    let mut px = Vec::with_capacity(((r - l) * (b - t)) as usize);
    for y in t..b {
        px.extend_from_slice(&s.px[(y * s.w + l) as usize..(y * s.w + r) as usize]);
    }
    Frame { s: Sprite { w: r - l, h: b - t, px }, dx: l, dy: t }
}

#[derive(Clone, Copy, PartialEq)]
enum Support {
    Ground,
    /// Fenêtre et sa position au dernier passage.
    Win(isize, i32),
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Drag { dx: f32, dy: f32 },
    Fall,
    Rest(Support),
    Fixed,
}

struct Decor {
    w: Wnd,
    c: DecorCfg,
    /// Point d'appui au sol (ou d'accroche pour un objet suspendu).
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    st: State,
    ms: f32,
    phase: f32,
    /// Durée de vie restante d'un cadeau tombé du traîneau.
    temp: Option<f32>,
    chute: bool,
    act: Option<(f32, f32)>,
    walk_t: f32,
    walk_v: f32,
    drawn: Option<(u8, i32, i32, i32)>,
    shown: bool,
    age: f32,
    redraw: bool,
}

struct Bubble {
    w: Wnd,
    left: f32,
    owner: isize,
    s: Sprite,
    at: Option<(i32, i32)>,
}

struct Popup {
    w: Wnd,
    scale: f32,
    dirty: bool,
    /// Actuellement devant les objets du bureau.
    raised: bool,
}

impl Popup {
    /// Actif, le panneau passe devant les objets ; sinon il se range derrière
    /// l'application que l'on vient d'ouvrir.
    fn stack(&mut self, fg: HWND) {
        let on = fg == self.w.h();
        if fg.is_null() || on == self.raised {
            return;
        }
        self.raised = on;
        let f = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe {
            SetWindowPos(self.w.h(), if on { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, f);
            let mut pid = 0;
            GetWindowThreadProcessId(fg, &mut pid);
            let normal = GetWindowLongW(fg, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST == 0;
            if !on && normal && pid != GetCurrentProcessId() {
                SetWindowPos(self.w.h(), fg, 0, 0, 0, 0, f);
            }
        }
        if on {
            under_snow(self.w);
        }
    }
}

struct AdventWin {
    p: Popup,
    bg: Sprite,
    hover: Option<advent::Hit>,
    msg: String,
    shake: Option<(u8, f32)>,
}

struct App {
    main: Wnd,
    cfg: Config,
    path: PathBuf,
    save_in: Option<f32>,
    tx: Sender<overlay::Cmd>,
    au: Sender<audio::Cmd>,
    panel: Panel,
    win: Option<Popup>,
    advent: Option<AdventWin>,
    decors: Vec<Decor>,
    bubbles: Vec<Bubble>,
    frost: Vec<(Wnd, Rect)>,
    frost_for: Vec<Monitor>,
    cache: HashMap<Key, Rc<Frame>>,
    cache_px: usize,
    scratch: Scratch,
    scene: Scene,
    battle: Option<(Wnd, Wnd)>,
    battle_cursor: HCURSOR,
    hidden: bool,
    rng: Rng,
    last: Instant,
    clock: f32,
    minute: u32,
    cd: Countdown,
    icon: HICON,
    taskbar_msg: u32,
    restored: bool,
    hinted: bool,
    lift: f32,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Accès à l'état. Renvoie `None` si un appel Windows nous rappelle pendant
/// qu'il est déjà utilisé : le message suit alors son traitement par défaut.
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

fn lparam_xy(l: LPARAM) -> (i32, i32) {
    ((l & 0xffff) as i16 as i32, ((l >> 16) & 0xffff) as i16 as i32)
}

/// Lignes d'appui visibles pour un objet situé en `x`.
fn supports(sc: &Scene, x: f32, half: f32, behind: bool) -> Vec<(f32, Support)> {
    let mut v = Vec::new();
    let xi = x as i32;
    if !behind {
        for (i, w) in sc.wins.iter().enumerate() {
            if w.snow && !w.taskbar && on_window(sc, i, xi, half) {
                v.push((w.rect.t as f32, Support::Win(w.id, w.rect.l)));
            }
        }
    }
    if let Some(m) = monitor_at(sc, xi) {
        v.push((ground(sc, m), Support::Ground));
    }
    v
}

/// Le bord supérieur de la fenêtre `i` est-il visible sous l'objet ?
fn on_window(sc: &Scene, i: usize, x: i32, half: f32) -> bool {
    let r = sc.wins[i].rect;
    let pad = (half * 0.35) as i32;
    x >= r.l + pad.min(r.w() / 2) - 1 && x <= r.r - pad.min(r.w() / 2) + 1 && !sc.wins[..i].iter().any(|f| f.rect.contains(x, r.t - 1) || f.rect.contains(x, r.t + 1))
}

fn monitor_at(sc: &Scene, x: i32) -> Option<&Monitor> {
    sc.monitors.iter().find(|m| x >= m.rect.l && x < m.rect.r).or(sc.monitors.first())
}

fn monitor_of(sc: &Scene, x: i32, y: i32) -> Option<&Monitor> {
    sc.monitors.iter().find(|m| m.rect.contains(x, y)).or_else(|| monitor_at(sc, x))
}

fn ground(sc: &Scene, m: &Monitor) -> f32 {
    let bar = |w: &&Win| w.taskbar && w.rect.l < m.rect.r && w.rect.r > m.rect.l && w.rect.t > m.rect.t && w.rect.t < m.rect.b;
    sc.wins.iter().find(bar).map_or(m.rect.b, |w| w.rect.t) as f32
}

impl Decor {
    fn grounded(&self, gravity: bool) -> bool {
        self.temp.is_some() || (gravity && !self.c.kind.info().hanging)
    }
    fn scale(&self) -> f32 {
        self.c.scale * self.ms
    }
    fn half(&self) -> f32 {
        self.c.kind.info().w * 0.5 * self.scale()
    }
}

impl App {
    // ------------------------------------------------------------- réglages

    fn push_settings(&mut self) {
        let _ = self.tx.send(overlay::Cmd::Settings { params: self.cfg.params(), eco: self.cfg.eco, hide_fullscreen: self.cfg.hide_fullscreen });
        self.save_in = Some(0.8);
        if let Some(p) = &mut self.win {
            p.dirty = true;
        }
    }

    fn save(&mut self) {
        self.save_in = None;
        self.cfg.decors = self
            .decors
            .iter()
            .filter(|d| d.temp.is_none())
            .map(|d| DecorCfg { x: d.x as i32, y: d.y as i32, ..d.c.clone() })
            .collect();
        let _ = self.cfg.save(&self.path);
    }

    fn sfx(&self, s: Sfx) {
        if self.cfg.sounds && !self.hidden {
            let _ = self.au.send(audio::Cmd::Sfx(s));
        }
    }

    fn set_flag(&mut self, f: Flag, on: bool) {
        match f {
            Flag::Snow => self.cfg.snow = on,
            Flag::Pile => self.cfg.pile = on,
            Flag::Icicles => self.cfg.icicles = on,
            Flag::Garland => self.cfg.garland = on,
            Flag::WindowLights => self.cfg.window_lights = on,
            Flag::Santa => self.cfg.santa = on,
            Flag::Train => self.cfg.train = on,
            Flag::Trail => self.cfg.trail = on,
            Flag::Sounds => self.cfg.sounds = on,
            Flag::HideFullscreen => self.cfg.hide_fullscreen = on,
            Flag::Eco => self.cfg.eco = on,
            Flag::Frost => {
                self.cfg.frost = on;
                self.frost_for.clear();
            }
            Flag::Cursor => {
                self.cfg.cursor = on;
                system::set_cursors(on && !self.hidden);
            }
            Flag::Wallpaper => self.set_wallpaper(on),
            Flag::Gravity => {
                self.cfg.gravity = on;
                for d in &mut self.decors {
                    if !matches!(d.st, State::Drag { .. }) {
                        d.st = if d.grounded(on) { State::Fall } else { State::Fixed };
                        d.vx = 0.0;
                        d.vy = 0.0;
                    }
                }
            }
            Flag::Autostart => {
                system::set_autostart(on);
                self.panel.autostart = system::autostart();
            }
        }
        self.push_settings();
    }

    fn flag(&self, f: Flag) -> bool {
        match f {
            Flag::Snow => self.cfg.snow,
            Flag::Pile => self.cfg.pile,
            Flag::Icicles => self.cfg.icicles,
            Flag::Frost => self.cfg.frost,
            Flag::Garland => self.cfg.garland,
            Flag::WindowLights => self.cfg.window_lights,
            Flag::Santa => self.cfg.santa,
            Flag::Train => self.cfg.train,
            Flag::Cursor => self.cfg.cursor,
            Flag::Trail => self.cfg.trail,
            Flag::Wallpaper => self.cfg.wallpaper,
            Flag::Gravity => self.cfg.gravity,
            Flag::Sounds => self.cfg.sounds,
            Flag::HideFullscreen => self.cfg.hide_fullscreen,
            Flag::Eco => self.cfg.eco,
            Flag::Autostart => self.panel.autostart,
        }
    }

    fn set_wallpaper(&mut self, on: bool) {
        self.cfg.wallpaper = on;
        if on {
            if let Some(old) = system::backup_wallpaper() {
                self.cfg.old_wallpaper = Some(old);
            }
            self.save();
            let r = self.scene.monitors.iter().map(|m| m.rect).max_by_key(|r| r.w() * r.h()).unwrap_or(Rect::new(0, 0, 1920, 1080));
            std::thread::spawn(move || system::christmas_wallpaper(r.w(), r.h()));
        } else if let Some(old) = &self.cfg.old_wallpaper {
            system::restore_wallpaper(old);
        }
    }

    fn play(&mut self, on: bool) {
        self.cfg.music = on;
        self.panel.playing = on;
        let _ = self.au.send(if on { audio::Cmd::Play(self.cfg.song) } else { audio::Cmd::Stop });
        self.push_settings();
    }

    fn all_on(&mut self) {
        let music = self.cfg.music;
        let wall = self.cfg.wallpaper;
        self.cfg.all_on();
        self.frost_for.clear();
        system::set_cursors(true);
        if !wall {
            self.set_wallpaper(true);
        }
        if !music {
            self.play(true);
        }
        if self.decors.iter().filter(|d| d.temp.is_none()).count() < 4 {
            self.starter_decors();
        }
        let _ = self.tx.send(overlay::Cmd::Santa);
        let _ = self.tx.send(overlay::Cmd::Train);
        self.push_settings();
    }

    /// Rend à Windows son apparence d'origine.
    fn restore(&mut self) {
        if self.restored {
            return;
        }
        self.restored = true;
        self.save();
        if self.cfg.cursor {
            system::set_cursors(false);
        }
        if self.cfg.wallpaper {
            if let Some(old) = &self.cfg.old_wallpaper {
                system::restore_wallpaper(old);
            }
        }
    }

    fn hide_all(&mut self, hide: bool) {
        self.hidden = hide;
        let _ = self.tx.send(overlay::Cmd::Hide(hide));
        if self.cfg.cursor {
            system::set_cursors(!hide);
        }
        if self.cfg.music {
            let _ = self.au.send(if hide { audio::Cmd::Stop } else { audio::Cmd::Play(self.cfg.song) });
        }
        if hide {
            self.end_battle();
            for b in self.bubbles.drain(..) {
                unsafe { DestroyWindow(b.w.h()) };
            }
        }
        for (w, _) in &self.frost {
            show(*w, !hide);
        }
    }

    // --------------------------------------------------------------- objets

    fn spawn(&mut self, c: DecorCfg, st: State, temp: Option<f32>) -> usize {
        let w = layered("WinterDecor", c.kind.info().name, FLOAT);
        let (x, y) = (c.x as f32, c.y as f32);
        let ms = monitor_of(&self.scene, c.x, c.y).map_or(1.0, |m| m.scale);
        self.decors.push(Decor {
            w,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            st,
            ms,
            phase: self.rng.f() * LOOP,
            temp,
            chute: temp.is_some(),
            act: None,
            walk_t: self.rng.range(0.5, 3.0),
            walk_v: 0.0,
            drawn: None,
            shown: false,
            age: 0.0,
            redraw: true,
            c,
        });
        let d = self.decors.last().unwrap();
        if d.c.behind {
            unsafe { SetWindowPos(d.w.h(), HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
        self.decors.len() - 1
    }

    /// Ajoute un objet depuis le panneau : il tombe du ciel.
    fn add(&mut self, k: Kind) {
        if self.decors.len() >= 60 {
            return;
        }
        let (cx, _) = cursor_pos();
        let Some(m) = monitor_at(&self.scene, cx).copied() else { return };
        let i = k.info();
        let r = m.rect;
        let (w, h) = (r.w() as f32, r.h() as f32);
        let falls = self.cfg.gravity && !i.hanging;
        // Sans gravité ou suspendu : posé dans la moitié haute, bien visible,
        // et si possible à côté du panneau plutôt que sur ses boutons.
        let panel = self.win.as_ref().map(|p| winrect(p.w)).unwrap_or_default();
        let half = i.w * 0.5 * m.scale;
        let (mut x, mut y) = (0.0, 0.0);
        for _ in 0..40 {
            x = r.l as f32 + self.rng.range(0.06, 0.94) * w;
            y = if falls { r.t as f32 + 40.0 } else { r.t as f32 + h * self.rng.range(0.22, 0.5) };
            if x + half < panel.l as f32 || x - half > panel.r as f32 || (falls && self.rng.chance(0.2)) {
                break;
            }
        }
        let same = self.decors.iter().filter(|d| d.c.kind == k).count() as u8;
        let c = DecorCfg { kind: k, variant: same % i.variants, x: x as i32, y: y as i32, scale: 1.0, flip: false, walk: k == Kind::Pingouin, behind: false };
        self.spawn(c, if falls { State::Fall } else { State::Fixed }, None);
        let _ = self.tx.send(overlay::Cmd::Powder(x, y - 30.0, 24));
        self.sfx(Sfx::Pop);
        self.save_in = Some(1.5);
    }

    /// Petite mise en scène du premier lancement.
    fn starter_decors(&mut self) {
        let Some(m) = self.scene.monitors.first().copied() else { return };
        let r = m.rect;
        for (k, v, u, s, walk) in [
            (Kind::Sapin, 0u8, 0.905f32, 1.05f32, false),
            (Kind::Cadeau, 0, 0.835, 0.62, false),
            (Kind::Cadeau, 2, 0.965, 0.7, false),
            (Kind::Bonhomme, 0, 0.075, 1.0, false),
            (Kind::Compte, 0, 0.185, 0.85, false),
            (Kind::Pingouin, 0, 0.5, 0.75, true),
        ] {
            let c = DecorCfg {
                kind: k,
                variant: v,
                x: r.l + (r.w() as f32 * u) as i32,
                y: r.t + r.h() / 3 + (self.rng.f() * 200.0) as i32,
                scale: s,
                flip: false,
                walk,
                behind: false,
            };
            let falls = self.cfg.gravity;
            let i = self.spawn(c, if falls { State::Fall } else { State::Fixed }, None);
            if !falls {
                self.decors[i].y = ground(&self.scene, &m);
            }
        }
    }

    fn remove(&mut self, i: usize) {
        let d = self.decors.remove(i);
        let _ = self.tx.send(overlay::Cmd::Powder(d.x, d.y - 40.0 * d.scale(), 40));
        unsafe { DestroyWindow(d.w.h()) };
        self.save_in = Some(0.8);
    }

    fn frame(&mut self, k: Kind, v: u8, scale: f32, flip: bool, f: u8) -> Rc<Frame> {
        let key = (k, v, (scale * 200.0) as u16, flip, f);
        if let Some(s) = self.cache.get(&key) {
            return s.clone();
        }
        // Au-delà de ~140 Mo on repart de zéro.
        if self.cache_px > 35_000_000 {
            self.cache.clear();
            self.cache_px = 0;
        }
        let s = art::render_decor(k, v, scale, f as f32 / FRAMES as f32, None, &self.cd);
        let fr = Rc::new(trim(&if flip { s.flipped() } else { s }));
        self.cache_px += fr.s.px.len();
        self.cache.insert(key, fr.clone());
        fr
    }

    fn step_decor(&mut self, i: usize, dt: f32) {
        let gravity = self.cfg.gravity;
        let d = &mut self.decors[i];
        let (ox, oy) = (d.x, d.y);
        d.age += dt;
        if let Some((t, dur)) = d.act {
            d.act = (t + dt < dur).then_some((t + dt, dur));
        }
        let mut land = 0.0f32;
        match d.st {
            State::Drag { dx, dy } => {
                let (cx, cy) = cursor_pos();
                let (nx, ny) = (cx as f32 + dx, cy as f32 + dy);
                let k = (dt * 16.0).min(1.0);
                d.vx += ((nx - d.x) / dt.max(0.004) - d.vx) * k;
                d.vy += ((ny - d.y) / dt.max(0.004) - d.vy) * k;
                d.x = nx;
                d.y = ny;
            }
            State::Fall => {
                let s = d.ms;
                if d.chute {
                    d.vy += (105.0 * s - d.vy) * (dt * 2.0).min(1.0);
                    d.vx = (d.age * 1.5).sin() * 34.0 * s;
                } else {
                    d.vy = (d.vy + 2300.0 * s * dt).min(2600.0 * s);
                    d.vx *= 1.0 - (0.9 * dt).min(0.5);
                }
                d.x += d.vx * dt;
                let ny = d.y + d.vy * dt;
                // Bords du bureau
                let l = self.scene.monitors.iter().map(|m| m.rect.l).min().unwrap_or(0) as f32;
                let r = self.scene.monitors.iter().map(|m| m.rect.r).max().unwrap_or(1920) as f32;
                let hw = (d.half() * 0.5).min((r - l) * 0.5);
                if d.x < l + hw || d.x > r - hw {
                    d.x = d.x.clamp(l + hw, r - hw);
                    d.vx *= -0.5;
                }
                let mut hit: Option<(f32, Support)> = None;
                if d.vy >= 0.0 {
                    for (y, s) in supports(&self.scene, d.x, d.half(), d.c.behind) {
                        let crossed = oy <= y + 2.0 && ny >= y;
                        // Lâché sous le sol : on remonte.
                        let under = s == Support::Ground && ny >= y;
                        if (crossed || under) && hit.is_none_or(|h| y < h.0) {
                            hit = Some((y, s));
                        }
                    }
                }
                match hit {
                    Some((y, sup)) => {
                        d.y = y;
                        land = d.vy;
                        if d.vy > 620.0 * d.ms && !d.chute {
                            d.vy *= -0.24;
                            d.vx *= 0.6;
                        } else {
                            d.vy = 0.0;
                            d.vx = 0.0;
                            d.st = State::Rest(sup);
                            self.save_in = Some(1.0);
                        }
                        d.chute = false;
                        d.redraw = true;
                    }
                    None => d.y = ny,
                }
            }
            State::Rest(sup) => {
                let mut edge = (f32::MIN, f32::MAX);
                match sup {
                    Support::Win(id, left) => match self.scene.wins.iter().position(|w| w.id == id) {
                        Some(k) => {
                            let r = self.scene.wins[k].rect;
                            d.x += (r.l - left) as f32;
                            d.y = r.t as f32;
                            d.st = State::Rest(Support::Win(id, r.l));
                            edge = (r.l as f32, r.r as f32);
                            if !self.scene.wins[k].snow || !on_window(&self.scene, k, d.x as i32, d.half()) {
                                d.st = State::Fall;
                                d.vy = 0.0;
                            }
                        }
                        None => {
                            d.st = State::Fall;
                            d.vy = 0.0;
                        }
                    },
                    Support::Ground => {
                        if let Some(m) = monitor_at(&self.scene, d.x as i32) {
                            let y = ground(&self.scene, m);
                            edge = (m.rect.l as f32, m.rect.r as f32);
                            if (d.y - y).abs() > 1.0 {
                                if d.y < y {
                                    d.st = State::Fall;
                                    d.vy = 0.0;
                                } else {
                                    d.y = y;
                                }
                            }
                        }
                    }
                }
                if d.c.walk && d.act.is_none() && matches!(d.st, State::Rest(_)) {
                    d.walk_t -= dt;
                    if d.walk_t <= 0.0 {
                        if d.walk_v == 0.0 {
                            d.walk_v = if self.rng.chance(0.5) { 1.0 } else { -1.0 } * self.rng.range(26.0, 44.0) * d.ms;
                            d.walk_t = self.rng.range(3.0, 9.0);
                        } else {
                            d.walk_v = 0.0;
                            d.walk_t = self.rng.range(1.5, 6.0);
                        }
                    }
                    let hw = d.half() * 0.6;
                    if edge.1 - edge.0 > hw * 3.0 {
                        if d.x + d.walk_v * dt < edge.0 + hw {
                            d.walk_v = d.walk_v.abs();
                        } else if d.x + d.walk_v * dt > edge.1 - hw {
                            d.walk_v = -d.walk_v.abs();
                        }
                        d.x += d.walk_v * dt;
                    }
                    let flip = d.walk_v < 0.0;
                    if d.walk_v != 0.0 && d.c.flip != flip {
                        d.c.flip = flip;
                        d.redraw = true;
                    }
                }
            }
            State::Fixed => {
                if d.grounded(gravity) {
                    d.st = State::Fall;
                }
            }
        }
        if let Some(m) = monitor_of(&self.scene, d.x as i32, (d.y - 4.0) as i32) {
            if m.scale != d.ms {
                d.ms = m.scale;
                d.redraw = true;
            }
        }
        if land > 380.0 * d.ms {
            let n = (land / d.ms / 45.0) as usize;
            let _ = self.tx.send(overlay::Cmd::Powder(d.x - d.half() * 0.5, d.y, n / 2));
            let _ = self.tx.send(overlay::Cmd::Powder(d.x + d.half() * 0.5, d.y, n / 2));
        }
        if d.temp.is_some() && land > 0.0 && !self.hinted {
            self.hinted = true;
            self.say(i, "Double-clique pour m'ouvrir !");
        }
        let d = &self.decors[i];
        if d.st != State::Fixed && (d.x - ox).abs() + (d.y - oy).abs() > 0.5 && self.save_in.is_none() && d.temp.is_none() && !d.c.walk {
            self.save_in = Some(2.0);
        }
    }

    fn draw_decor(&mut self, i: usize) {
        let vis = {
            let d = &self.decors[i];
            !self.hidden && !monitor_of(&self.scene, d.x as i32, (d.y - 4.0) as i32).is_some_and(|m| m.hidden)
        };
        let clock = self.clock;
        let d = &mut self.decors[i];
        if vis != d.shown {
            d.shown = vis;
            d.redraw = true;
            show(d.w, vis);
        }
        if !vis {
            return;
        }
        let info = d.c.kind.info();
        let s = d.scale();
        let bob = if d.walk_v != 0.0 && matches!(d.st, State::Rest(_)) { ((clock * 9.0).sin().abs() * 4.0 * s) as i32 } else { 0 };
        let (w, h, foot) = if d.chute { (200.0, 270.0, 8.0) } else { (info.w + PAD_X * 2.0, info.h + PAD_TOP, info.foot) };
        // Un objet suspendu est tenu par le haut, les autres par le pied.
        let left = (d.x - w * 0.5 * s).round() as i32;
        let top = if info.hanging { (d.y - PAD_TOP * s).round() as i32 } else { (d.y - (h - foot) * s).round() as i32 - bob };
        let (k, v, flip, wnd) = (d.c.kind, d.c.variant, d.c.flip, d.w);
        if let Some((t, dur)) = d.act {
            d.drawn = None;
            let f = trim(&art::render_decor(k, v, s, ((clock + d.phase) / LOOP).fract(), Some(t / dur), &self.cd));
            self.scratch.show(wnd, &f.s, left + f.dx, top + f.dy);
            return;
        }
        if d.chute {
            d.drawn = None;
            let sway = -(d.age * 1.5).cos() * 7.0;
            let f = trim(&art::parachute(s, v, sway));
            self.scratch.show(wnd, &f.s, left + f.dx, top + f.dy);
            return;
        }
        let still = matches!(k, Kind::SapinNeige | Kind::SucreOrge);
        let fr = if still { 0 } else { (((clock + d.phase) / LOOP).fract() * FRAMES as f32) as u8 };
        let key = (fr, left, top, (s * 200.0) as i32);
        if d.drawn == Some(key) && !d.redraw {
            return;
        }
        let same = !d.redraw && d.drawn.is_some_and(|o| o.0 == fr && o.3 == key.3);
        d.drawn = Some(key);
        d.redraw = false;
        let f = self.frame(k, v, s, flip, fr);
        if same {
            // Seule la position change : inutile de renvoyer l'image.
            unsafe { SetWindowPos(wnd.h(), null_mut(), left + f.dx, top + f.dy, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW) };
        } else {
            self.scratch.show(wnd, &f.s, left + f.dx, top + f.dy);
        }
    }

    fn say(&mut self, i: usize, msg: &str) {
        let d = &self.decors[i];
        let id = d.w.0;
        for b in self.bubbles.iter().filter(|b| b.owner == id) {
            unsafe { DestroyWindow(b.w.h()) };
        }
        self.bubbles.retain(|b| b.owner != id);
        let s = panel::bubble(d.ms, msg);
        let w = layered("WinterGhost", "Bulle", GHOST);
        self.bubbles.push(Bubble { w, left: 2.6 + msg.chars().count() as f32 * 0.055, owner: id, s, at: None });
        self.place_bubble(self.bubbles.len() - 1);
        show(w, true);
    }

    fn place_bubble(&mut self, n: usize) {
        let b = &self.bubbles[n];
        let Some(d) = self.decors.iter().find(|d| d.w.0 == b.owner) else { return };
        let i = d.c.kind.info();
        let top = if i.hanging { d.y } else { d.y - i.h * d.scale() };
        let mut x = d.x as i32 - b.s.w / 2;
        let mut y = top as i32 - b.s.h - 2;
        if let Some(m) = monitor_of(&self.scene, d.x as i32, d.y as i32 - 4) {
            x = x.clamp(m.rect.l + 4, (m.rect.r - b.s.w - 4).max(m.rect.l + 4));
            y = y.max(m.rect.t + 4);
        }
        if self.bubbles[n].at != Some((x, y)) {
            self.bubbles[n].at = Some((x, y));
            let b = &self.bubbles[n];
            self.scratch.show(b.w, &b.s, x, y);
        }
    }

    /// Double-clic : chaque objet a sa surprise.
    fn action(&mut self, i: usize) {
        let d = &mut self.decors[i];
        if d.act.is_some() || d.chute {
            return;
        }
        let k = d.c.kind;
        let (x, y, s) = (d.x, d.y, d.scale());
        let h = k.info().h * s;
        match k {
            Kind::Cadeau => {
                d.act = Some((0.0, 4.2));
                if d.temp.is_some() {
                    d.temp = Some(5.5);
                }
                let _ = self.tx.send(overlay::Cmd::Confetti(x, y - h * 0.6));
                self.sfx(Sfx::Gift);
                let m = words::GIFTS[self.rng.below(words::GIFTS.len())];
                self.say(i, m);
                return;
            }
            Kind::BouleNeige => {
                d.act = Some((0.0, 5.0));
                self.sfx(Sfx::Bell);
            }
            Kind::Cloches => {
                d.act = Some((0.0, 3.0));
                self.sfx(Sfx::Bell);
                self.sfx(Sfx::Sleigh);
            }
            Kind::Sapin => {
                d.act = Some((0.0, 4.0));
                let _ = self.tx.send(overlay::Cmd::Confetti(x, y - h * 0.95));
                self.sfx(Sfx::Bell);
            }
            Kind::Compte => {
                let _ = self.tx.send(overlay::Cmd::Fireworks(4.0));
            }
            _ => {
                if k == Kind::Bonhomme {
                    d.act = Some((0.0, 1.8));
                }
                if k.info().alive && matches!(d.st, State::Rest(_)) {
                    d.st = State::Fall;
                    d.y -= 2.0;
                    d.vy = -640.0 * d.ms;
                }
                let _ = self.tx.send(overlay::Cmd::Powder(x, y - h * 0.4, 20));
                self.sfx(Sfx::Pop);
            }
        }
        let l = words::lines(k);
        if !l.is_empty() {
            let m = l[self.rng.below(l.len())];
            self.say(i, m);
        }
    }

    fn find(&self, h: HWND) -> Option<usize> {
        self.decors.iter().position(|d| d.w.h() == h)
    }

    fn decor_command(&mut self, i: usize, cmd: u32) {
        let v = self.decors[i].c.kind.info().variants;
        let d = &mut self.decors[i];
        d.redraw = true;
        match cmd {
            1 => d.c.variant = (d.c.variant + 1) % v,
            2 => d.c.scale = (d.c.scale * 1.2).min(2.5),
            3 => d.c.scale = (d.c.scale / 1.2).max(0.35),
            4 => d.c.scale = 1.0,
            5 => d.c.flip = !d.c.flip,
            6 => {
                d.c.walk = !d.c.walk;
                d.walk_v = 0.0;
                d.walk_t = 0.2;
            }
            7 => {
                d.c.behind = !d.c.behind;
                let z = if d.c.behind { HWND_BOTTOM } else { HWND_TOPMOST };
                unsafe {
                    if d.c.behind {
                        SetWindowPos(d.w.h(), HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                    SetWindowPos(d.w.h(), z, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
                if matches!(d.st, State::Rest(Support::Win(..))) {
                    d.st = State::Fall;
                }
            }
            8 => {
                let mut c = d.c.clone();
                c.x = (d.x + d.half() * 1.2) as i32;
                c.y = d.y as i32 - 2;
                let st = if d.grounded(self.cfg.gravity) { State::Fall } else { State::Fixed };
                if self.decors.len() < 60 {
                    self.spawn(c, st, None);
                }
            }
            9 => return self.remove(i),
            10 => return self.open_panel(),
            _ => {}
        }
        self.save_in = Some(0.8);
    }

    // ------------------------------------------------------------- fenêtres

    fn popup(&self, class: &str, title: &str, w: f32, h: f32) -> Popup {
        let (cx, cy) = cursor_pos();
        let m = monitor_of(&self.scene, cx, cy).copied().unwrap_or(Monitor { rect: Rect::new(0, 0, 1280, 720), scale: 1.0, hidden: false });
        let work = Rect::new(m.rect.l, m.rect.t, m.rect.r, ground(&self.scene, &m) as i32);
        let scale = m.scale.min(work.h() as f32 / h).min(work.w() as f32 / w);
        let wnd = layered(class, title, WS_EX_APPWINDOW);
        let (pw, ph) = ((w * scale) as i32, (h * scale) as i32);
        unsafe {
            SetWindowLongPtrW(wnd.h(), GWLP_USERDATA, (panel::M * scale) as isize);
            SetWindowLongW(wnd.h(), GWL_STYLE, (WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU) as i32);
            SetWindowPos(wnd.h(), null_mut(), work.l + (work.w() - pw) / 2, work.t + (work.h() - ph) / 2, pw, ph, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        Popup { w: wnd, scale, dirty: true, raised: false }
    }

    fn open_panel(&mut self) {
        if self.win.is_none() {
            self.win = Some(self.popup("WinterPanel", "Winter Windows", panel::W + 2.0 * panel::M, panel::H + 2.0 * panel::M));
        }
        self.draw_popups(0.0);
        if let Some(p) = &self.win {
            front(p.w);
        }
    }

    fn close_panel(&mut self) {
        if let Some(p) = self.win.take() {
            unsafe { DestroyWindow(p.w.h()) };
            self.panel.hover = None;
            self.panel.pressed = None;
        }
    }

    fn open_advent(&mut self) {
        let (y, m, d, ..) = system::now();
        if m == 12 && self.cfg.advent_year != y {
            self.cfg.advent_year = y;
            self.cfg.advent_opened.clear();
        }
        if self.advent.is_none() {
            let p = self.popup("WinterAdvent", "Calendrier de l'Avent", advent::W + 2.0 * panel::M, advent::H + 2.0 * panel::M);
            let bg = advent::background(p.scale);
            let msg = match (m, d) {
                (12, 1..=24) if !self.cfg.advent_opened.contains(&(d as u8)) => format!("La case {d} t'attend. Clique dessus pour l'ouvrir !"),
                (12, 1..=24) => "Tu as déjà ouvert la case du jour. Clique sur une case pour la relire.".into(),
                (12, _) => "Noël est passé, mais toutes les cases restent ouvertes pour toi.".into(),
                (1, _) => "Encore quelques jours pour ouvrir les cases oubliées.".into(),
                _ => "Le calendrier s'ouvre le 1er décembre. Patience !".into(),
            };
            self.advent = Some(AdventWin { p, bg, hover: None, msg, shake: None });
        }
        self.draw_popups(0.0);
        if let Some(a) = &self.advent {
            front(a.p.w);
        }
    }

    fn close_advent(&mut self) {
        if let Some(a) = self.advent.take() {
            unsafe { DestroyWindow(a.p.w.h()) };
        }
    }

    fn advent_click(&mut self, h: advent::Hit) {
        let (_, m, d, ..) = system::now();
        let mut fx = None;
        let Some(a) = &mut self.advent else { return };
        if let advent::Hit::Day(n) = h {
            a.p.dirty = true;
            if self.cfg.advent_opened.contains(&n) {
                a.msg = words::ADVENT[n as usize - 1].0.into();
            } else if words::can_open(n, m, d) {
                self.cfg.advent_opened.push(n);
                a.msg = words::ADVENT[n as usize - 1].0.into();
                fx = Some(Sfx::Gift);
                let (x, y) = cursor_pos();
                let _ = self.tx.send(overlay::Cmd::Confetti(x as f32, y as f32));
                self.save_in = Some(0.5);
            } else {
                a.shake = Some((n, 0.0));
                a.msg = if m == 12 { format!("Pas si vite ! La case {n} s'ouvre le {n} décembre.") } else { "Le calendrier s'ouvre le 1er décembre. Patience !".into() };
                fx = Some(Sfx::Pop);
            }
        }
        if let Some(f) = fx {
            self.sfx(f);
        }
    }

    fn draw_popups(&mut self, dt: f32) {
        if let Some(p) = &mut self.win {
            if matches!(self.panel.hover, Some(Item::Add(_))) {
                let old = (self.panel.t * FRAMES as f32) as i32;
                self.panel.t = (self.panel.t + dt / LOOP).fract();
                p.dirty |= old != (self.panel.t * FRAMES as f32) as i32;
            }
            if p.dirty && unsafe { IsIconic(p.w.h()) } == 0 {
                p.dirty = false;
                let s = self.panel.render(p.scale, &self.cfg, &self.cd);
                let r = winrect(p.w);
                self.scratch.show(p.w, &s, r.l, r.t);
            }
        }
        if let Some(a) = &mut self.advent {
            if let Some((d, t)) = a.shake {
                a.p.dirty = true;
                a.shake = (t < 0.5).then_some((d, t + dt));
            }
            if a.p.dirty && unsafe { IsIconic(a.p.w.h()) } == 0 {
                a.p.dirty = false;
                let (_, m, d, ..) = system::now();
                let s = advent::render(
                    a.p.scale,
                    &a.bg,
                    &advent::View {
                        year: if self.cfg.advent_year > 0 { self.cfg.advent_year } else { system::now().0 },
                        opened: &self.cfg.advent_opened,
                        hover: a.hover,
                        message: &a.msg,
                        available: &|n| words::can_open(n, m, d),
                        shake: a.shake,
                    },
                );
                let r = winrect(a.p.w);
                self.scratch.show(a.p.w, &s, r.l, r.t);
            }
        }
    }

    fn panel_click(&mut self, it: Item) {
        match it {
            Item::Close => self.close_panel(),
            Item::Add(k) => self.add(k),
            Item::Flag(f) => {
                let v = self.flag(f);
                self.set_flag(f, !v);
                self.sfx(Sfx::Pop);
            }
            Item::Play => self.play(!self.panel.playing),
            Item::Next => {
                self.cfg.song = (self.cfg.song + 1) % SONGS.len();
                self.play(true);
            }
            Item::Santa => {
                let _ = self.tx.send(overlay::Cmd::Santa);
            }
            Item::Battle => self.start_battle(),
            Item::Fireworks => {
                let _ = self.tx.send(overlay::Cmd::Fireworks(9.0));
            }
            Item::Advent => self.open_advent(),
            Item::AllOn => self.all_on(),
            Item::Clear => {
                while !self.decors.is_empty() {
                    self.remove(0);
                }
            }
            Item::Drag | Item::Slide(_) => {}
        }
        if let Some(p) = &mut self.win {
            p.dirty = true;
        }
    }

    fn slide(&mut self, s: panel::Slide, x: f32) {
        let v = self.panel.slide_value(s, x);
        match s {
            panel::Slide::Amount => self.cfg.amount = v,
            panel::Slide::Wind => self.cfg.wind = v,
            panel::Slide::Height => self.cfg.pile_height = v,
            panel::Slide::Volume => {
                self.cfg.volume = v;
                let _ = self.au.send(audio::Cmd::Volume(v));
            }
        }
        self.push_settings();
    }

    // ------------------------------------------------- bataille, givre, etc.

    fn start_battle(&mut self) {
        if self.battle.is_some() || self.hidden {
            return;
        }
        if let Some(p) = &self.win {
            unsafe { ShowWindow(p.w.h(), SW_MINIMIZE) };
        }
        let all = self.scene.monitors.iter().fold(Rect::default(), |a, m| a.union(&m.rect));
        let m = monitor_at(&self.scene, cursor_pos().0).copied();
        // Presque invisible, mais assez opaque pour recevoir les clics.
        let w = layered("WinterBattle", "Bataille de boules de neige", WS_EX_TOOLWINDOW | WS_EX_TOPMOST);
        let b = layered("WinterGhost", "Consigne", GHOST);
        unsafe {
            SetLayeredWindowAttributes(w.h(), 0, 1, LWA_ALPHA);
            SetWindowPos(w.h(), HWND_TOPMOST, all.l, all.t, all.w(), all.h(), SWP_SHOWWINDOW);
            SetForegroundWindow(w.h());
            RegisterHotKey(self.main.h(), HK_ESC, 0, VK_ESCAPE as u32);
        }
        if let Some(m) = m {
            let s = panel::battle_banner(m.scale);
            self.scratch.show(b, &s, m.rect.l + (m.rect.w() - s.w) / 2, m.rect.t + (54.0 * m.scale) as i32);
            show(b, true);
            topmost(b);
        }
        self.battle = Some((w, b));
    }

    fn end_battle(&mut self) {
        if let Some((w, b)) = self.battle.take() {
            unsafe {
                UnregisterHotKey(self.main.h(), HK_ESC);
                DestroyWindow(w.h());
                DestroyWindow(b.h());
            }
            if let Some(p) = &mut self.win {
                p.dirty = true;
                unsafe { ShowWindow(p.w.h(), SW_RESTORE) };
            }
        }
    }

    fn sync_frost(&mut self) {
        let ms = &self.scene.monitors;
        if self.cfg.frost && self.frost_for == *ms && !ms.is_empty() || (!self.cfg.frost && self.frost.is_empty()) {
            return;
        }
        let same_layout = self.frost_for.len() == ms.len() && self.frost_for.iter().zip(ms).all(|(a, b)| a.rect == b.rect && a.scale == b.scale);
        if self.cfg.frost && same_layout {
            for (w, r) in &self.frost {
                let hid = ms.iter().any(|m| m.rect == *r && m.hidden);
                show(*w, !hid && !self.hidden);
            }
            self.frost_for = ms.clone();
            return;
        }
        for (w, _) in self.frost.drain(..) {
            unsafe { DestroyWindow(w.h()) };
        }
        self.frost_for = ms.clone();
        if !self.cfg.frost {
            return;
        }
        for m in &self.frost_for {
            let n = (m.rect.h().min(m.rect.w()) as f32 * 0.24) as u32;
            for c in 0..4u32 {
                let mut s = art::frost(n, c * 7 + 1);
                if c % 2 == 1 {
                    s = s.flipped();
                }
                if c >= 2 {
                    let rows: Vec<&[u32]> = s.px.chunks_exact(s.w as usize).rev().collect();
                    s = Sprite { w: s.w, h: s.h, px: rows.concat() };
                }
                let w = layered("WinterGhost", "Givre", GHOST);
                let x = if c % 2 == 1 { m.rect.r - s.w } else { m.rect.l };
                let y = if c >= 2 { m.rect.b - s.h } else { m.rect.t };
                self.scratch.show(w, &s, x, y);
                if !m.hidden && !self.hidden {
                    show(w, true);
                }
                self.frost.push((w, m.rect));
            }
        }
    }

    fn overlay_event(&mut self, code: usize, l: isize) {
        match code {
            0 => self.sfx(Sfx::Sleigh),
            1 => self.sfx(Sfx::Train),
            2 => {
                let n = self.decors.iter().filter(|d| d.temp.is_some()).count();
                if n < 4 {
                    let (x, y) = unpack(l);
                    let c = DecorCfg { kind: Kind::Cadeau, variant: self.rng.below(5) as u8, x, y: y + 60, scale: 0.6, flip: false, walk: false, behind: false };
                    self.spawn(c, State::Fall, Some(100.0));
                }
            }
            3 => self.sfx(Sfx::Splat),
            _ => self.sfx(Sfx::Boom),
        }
    }

    fn every_minute(&mut self) {
        let (y, m, d, h, mi) = system::now();
        if self.minute == mi {
            return;
        }
        let first = self.minute == 99;
        self.minute = mi;
        let cd = Countdown::for_date(y, m, d);
        if cd != self.cd {
            self.cd = cd;
            self.cache.retain(|k, _| k.0 != Kind::Compte);
            for d in &mut self.decors {
                d.redraw = true;
            }
            for p in self.win.iter_mut() {
                p.dirty = true;
            }
        }
        if !first && h == 0 && mi == 0 {
            match (m, d) {
                (12, 25) => {
                    let _ = self.tx.send(overlay::Cmd::Santa);
                    let _ = self.tx.send(overlay::Cmd::Fireworks(12.0));
                }
                (1, 1) => {
                    let _ = self.tx.send(overlay::Cmd::Fireworks(60.0));
                }
                _ => {}
            }
        }
    }

    fn tick(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().clamp(0.0, 0.05);
        self.last = Instant::now();
        self.clock += dt;
        if let Ok(s) = SCENE.lock() {
            if s.wins != self.scene.wins {
                self.scene.wins = s.wins.clone();
            }
            if s.monitors != self.scene.monitors {
                self.scene.monitors = s.monitors.clone();
            }
        }
        if self.scene.monitors.is_empty() {
            return;
        }
        if self.cfg.first_run {
            self.cfg.first_run = false;
            self.starter_decors();
            self.save_in = Some(3.0);
        }
        self.every_minute();
        self.sync_frost();
        for i in 0..self.decors.len() {
            self.step_decor(i, dt);
            self.draw_decor(i);
        }
        let mut i = 0;
        while i < self.decors.len() {
            if let Some(t) = &mut self.decors[i].temp {
                *t -= dt;
                if *t <= 0.0 {
                    self.remove(i);
                    continue;
                }
            }
            i += 1;
        }
        for i in (0..self.bubbles.len()).rev() {
            self.bubbles[i].left -= dt;
            let gone = !self.decors.iter().any(|d| d.w.0 == self.bubbles[i].owner);
            if self.bubbles[i].left <= 0.0 || gone {
                let b = self.bubbles.remove(i);
                unsafe { DestroyWindow(b.w.h()) };
            } else {
                self.place_bubble(i);
            }
        }
        let fg = unsafe { GetForegroundWindow() };
        if let Some(p) = &mut self.win {
            p.stack(fg);
        }
        if let Some(a) = &mut self.advent {
            a.p.stack(fg);
        }
        self.lift += dt;
        let dragging = self.decors.iter().any(|d| matches!(d.st, State::Drag { .. }));
        if self.lift > 0.8 && !dragging {
            self.lift = 0.0;
            for p in self.win.iter().chain(self.advent.as_ref().map(|a| &a.p)).filter(|p| p.raised) {
                under_snow(p.w);
            }
        }
        self.draw_popups(dt);
        if let Some(t) = &mut self.save_in {
            *t -= dt;
            if *t <= 0.0 {
                self.save();
            }
        }
    }

    fn tray(&self, add: bool) {
        unsafe {
            let mut n = self.tray_data();
            n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            n.uCallbackMessage = WM_TRAY;
            n.hIcon = self.icon;
            copy_wide(&mut n.szTip, "Winter Windows : clic pour ouvrir l'atelier de Noël");
            Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &n);
        }
    }

    fn tray_data(&self) -> NOTIFYICONDATAW {
        let mut n: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        n.hWnd = self.main.h();
        n.uID = 1;
        n
    }
}

fn copy_wide(dst: &mut [u16], s: &str) {
    let n = dst.len() - 1;
    for (d, c) in dst.iter_mut().zip(s.encode_utf16().take(n)) {
        *d = c;
    }
}

fn winrect(w: Wnd) -> Rect {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(w.h(), &mut r);
        Rect::new(r.left, r.top, r.right, r.bottom)
    }
}

/// Place une fenêtre devant les objets, mais sous les flocons.
fn under_snow(w: Wnd) {
    let c = wide("WinterSnow");
    unsafe {
        let snow = FindWindowW(c.as_ptr(), null());
        if !snow.is_null() {
            SetWindowPos(w.h(), snow, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}

fn front(w: Wnd) {
    unsafe {
        ShowWindow(w.h(), if IsIconic(w.h()) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(w.h());
    }
}

// ------------------------------------------------------------------- menus

struct Menu(HMENU);

impl Menu {
    fn new() -> Self {
        Menu(unsafe { CreatePopupMenu() })
    }
    fn add(&self, id: u32, label: &str, checked: bool) {
        let l = wide(label);
        unsafe { AppendMenuW(self.0, MF_STRING | if checked { MF_CHECKED } else { 0 }, id as usize, l.as_ptr()) };
    }
    fn sep(&self) {
        unsafe { AppendMenuW(self.0, MF_SEPARATOR, 0, null()) };
    }
    fn sub(&self, m: Menu, label: &str) {
        let l = wide(label);
        unsafe { AppendMenuW(self.0, MF_POPUP, m.0 as usize, l.as_ptr()) };
        std::mem::forget(m);
    }
    /// Affiche le menu et renvoie la commande choisie (0 si aucune).
    fn track(self, owner: HWND) -> u32 {
        let (x, y) = cursor_pos();
        unsafe {
            SetForegroundWindow(owner);
            let c = TrackPopupMenu(self.0, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, x, y, 0, owner, null());
            PostMessageW(owner, WM_NULL, 0, 0);
            c as u32
        }
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        unsafe { DestroyMenu(self.0) };
    }
}

fn tray_menu(main: HWND) {
    let Some(m) = with(|a| {
        let m = Menu::new();
        m.add(1, "Ouvrir l'atelier de Noël", false);
        unsafe { SetMenuDefaultItem(m.0, 1, 0) };
        m.sep();
        let o = Menu::new();
        for (i, k) in KINDS.iter().enumerate() {
            o.add(100 + i as u32, k.info().name, false);
        }
        m.sub(o, "Ajouter un objet");
        let f = Menu::new();
        for (i, (fl, l)) in FLAGS.iter().enumerate() {
            f.add(200 + i as u32, l, a.flag(*fl));
        }
        m.sub(f, "Magie");
        let s = Menu::new();
        s.add(20, if a.panel.playing { "Arrêter la musique" } else { "Lancer la musique" }, false);
        s.sep();
        for (i, g) in SONGS.iter().enumerate() {
            s.add(300 + i as u32, g.title, a.panel.playing && a.cfg.song == i);
        }
        m.sub(s, "Boîte à musique");
        m.sep();
        m.add(2, "Appeler le Père Noël", false);
        m.add(3, "Faire passer le petit train", false);
        m.add(4, "Bataille de boules de neige\tCtrl+Alt+B", false);
        m.add(5, "Feu d'artifice", false);
        m.add(6, "Calendrier de l'Avent", false);
        m.sep();
        m.add(7, "Tout cacher\tCtrl+Alt+N", a.hidden);
        m.add(8, "Quitter", false);
        m
    }) else {
        return;
    };
    let c = m.track(main);
    with(|a| match c {
        1 => a.open_panel(),
        2 => a.panel_click(Item::Santa),
        3 => {
            let _ = a.tx.send(overlay::Cmd::Train);
        }
        4 => a.start_battle(),
        5 => a.panel_click(Item::Fireworks),
        6 => a.open_advent(),
        7 => {
            let h = !a.hidden;
            a.hide_all(h);
        }
        8 => unsafe {
            PostMessageW(main, WM_QUIT_ALL, 0, 0);
        },
        20 => {
            let p = !a.panel.playing;
            a.play(p);
        }
        100..=199 => {
            if let Some(k) = KINDS.get(c as usize - 100) {
                a.add(*k);
            }
        }
        200..=299 => {
            if let Some((f, _)) = FLAGS.get(c as usize - 200) {
                let v = a.flag(*f);
                a.set_flag(*f, !v);
            }
        }
        300..=399 => {
            a.cfg.song = (c as usize - 300) % SONGS.len();
            a.play(true);
        }
        _ => {}
    });
}

fn decor_menu(main: HWND, h: HWND) {
    let Some(Some(m)) = with(|a| {
        let i = a.find(h)?;
        let d = &a.decors[i];
        let inf = d.c.kind.info();
        let m = Menu::new();
        if inf.variants > 1 {
            m.add(1, "Changer de couleur", false);
        }
        m.add(2, "Agrandir", false);
        m.add(3, "Réduire", false);
        m.add(4, "Taille normale", false);
        m.add(5, "Retourner", d.c.flip);
        if inf.alive {
            m.add(6, "Se promener", d.c.walk);
        }
        m.add(7, "Derrière les fenêtres", d.c.behind);
        m.sep();
        m.add(8, "Dupliquer", false);
        m.add(9, "Enlever", false);
        m.sep();
        m.add(10, "Ouvrir l'atelier de Noël", false);
        Some(m)
    }) else {
        return;
    };
    let c = m.track(main);
    with(|a| {
        if let Some(i) = a.find(h) {
            a.decor_command(i, c);
        }
    });
}

// ------------------------------------------------------ procédures fenêtres

unsafe extern "system" fn main_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER => {
            with(|a| a.tick());
            return 0;
        }
        WM_TRAY => {
            match l as u32 & 0xffff {
                WM_LBUTTONUP => {
                    with(|a| if a.hidden { a.hide_all(false) } else { a.open_panel() });
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => tray_menu(h),
                _ => {}
            }
            return 0;
        }
        WM_EVENT => {
            with(|a| a.overlay_event(w, l));
            return 0;
        }
        WM_DECOR_MENU => {
            decor_menu(h, w as HWND);
            return 0;
        }
        WM_SHOW => {
            with(|a| {
                if a.hidden {
                    a.hide_all(false);
                }
                a.open_panel()
            });
            return 0;
        }
        audio::WM_SONG => {
            with(|a| {
                a.cfg.song = w % SONGS.len();
                a.push_settings();
            });
            return 0;
        }
        WM_HOTKEY => {
            with(|a| match w as i32 {
                HK_HIDE => {
                    let v = !a.hidden;
                    a.hide_all(v);
                }
                HK_BATTLE => if a.battle.is_some() { a.end_battle() } else { a.start_battle() },
                HK_ESC => a.end_battle(),
                _ => {}
            });
            return 0;
        }
        WM_QUIT_ALL | WM_CLOSE => {
            with(|a| {
                a.restore();
                a.tray(false);
                let _ = a.tx.send(overlay::Cmd::Quit);
            });
            PostQuitMessage(0);
            return 0;
        }
        WM_ENDSESSION if w != 0 => {
            with(|a| a.restore());
            return 0;
        }
        _ => {}
    }
    if m != 0 && with(|a| a.taskbar_msg == m).unwrap_or(false) {
        // L'explorateur a redémarré : on remet l'icône et les curseurs.
        with(|a| a.tray(true));
        return 0;
    }
    DefWindowProcW(h, m, w, l)
}

unsafe extern "system" fn decor_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_LBUTTONDOWN => {
            with(|a| {
                if let Some(i) = a.find(h) {
                    let (cx, cy) = cursor_pos();
                    let d = &mut a.decors[i];
                    d.chute = false;
                    d.walk_v = 0.0;
                    d.st = State::Drag { dx: d.x - cx as f32, dy: d.y - cy as f32 };
                    (d.vx, d.vy) = (0.0, 0.0);
                    if !d.c.behind {
                        topmost(d.w);
                    }
                    SetCapture(h);
                }
            });
            return 0;
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let ok = with(|a| {
                let g = a.cfg.gravity;
                if let Some(i) = a.find(h) {
                    let d = &mut a.decors[i];
                    if matches!(d.st, State::Drag { .. }) {
                        d.st = if d.grounded(g) { State::Fall } else { State::Fixed };
                        d.vx = d.vx.clamp(-1500.0, 1500.0);
                        d.vy = d.vy.clamp(-1500.0, 1500.0);
                        a.save_in = Some(1.0);
                    }
                }
            });
            if m == WM_LBUTTONUP && ok.is_some() {
                ReleaseCapture();
            }
            return 0;
        }
        WM_LBUTTONDBLCLK => {
            with(|a| if let Some(i) = a.find(h) { a.action(i) });
            return 0;
        }
        WM_RBUTTONUP => {
            // Le menu s'ouvre hors de cette procédure, l'état étant libre.
            if let Some(main) = with(|a| a.main) {
                PostMessageW(main.h(), WM_DECOR_MENU, h as WPARAM, 0);
            }
            return 0;
        }
        WM_MOUSEWHEEL => {
            with(|a| {
                if let Some(i) = a.find(h) {
                    let n = ((w >> 16) & 0xffff) as i16 as f32 / 120.0;
                    let d = &mut a.decors[i];
                    d.c.scale = (d.c.scale * 1.08f32.powf(n)).clamp(0.35, 2.5);
                    d.redraw = true;
                    a.save_in = Some(1.0);
                }
            });
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

unsafe extern "system" fn popup_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    #[derive(PartialEq, Clone, Copy)]
    enum Which {
        Panel,
        Advent,
    }
    let which = with(|a| {
        if a.win.as_ref().is_some_and(|p| p.w.h() == h) {
            Some((Which::Panel, a.win.as_ref().unwrap().scale))
        } else {
            a.advent.as_ref().filter(|p| p.p.w.h() == h).map(|p| (Which::Advent, p.p.scale))
        }
    })
    .flatten();
    let Some((which, scale)) = which else { return DefWindowProcW(h, m, w, l) };
    let at = |l: LPARAM| {
        let (x, y) = lparam_xy(l);
        (x as f32 / scale, y as f32 / scale)
    };
    match m {
        WM_NCHITTEST => {
            let (sx, sy) = lparam_xy(l);
            let r = winrect(Wnd(h as isize));
            let (x, y) = ((sx - r.l) as f32 / scale, (sy - r.t) as f32 / scale);
            let drag = with(|a| match which {
                Which::Panel => a.panel.hit(x, y) == Some(Item::Drag),
                Which::Advent => advent::hit(x, y) == Some(advent::Hit::Drag),
            });
            return if drag == Some(true) { HTCAPTION } else { HTCLIENT } as LRESULT;
        }
        WM_MOUSEMOVE => {
            let (x, y) = at(l);
            with(|a| match which {
                Which::Panel => {
                    if let Some(Item::Slide(s)) = a.panel.pressed {
                        a.slide(s, x);
                    }
                    let hv = a.panel.hit(x, y);
                    if hv != a.panel.hover {
                        a.panel.hover = hv;
                        a.win.as_mut().unwrap().dirty = true;
                    }
                }
                Which::Advent => {
                    let v = a.advent.as_mut().unwrap();
                    let hv = advent::hit(x, y);
                    if hv != v.hover {
                        v.hover = hv;
                        v.p.dirty = true;
                    }
                }
            });
            let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
            return 0;
        }
        WM_MOUSELEAVE => {
            with(|a| match which {
                Which::Panel => {
                    a.panel.hover = None;
                    a.win.as_mut().unwrap().dirty = true;
                }
                Which::Advent => {
                    let v = a.advent.as_mut().unwrap();
                    v.hover = None;
                    v.p.dirty = true;
                }
            });
            return 0;
        }
        WM_LBUTTONDOWN => {
            let (x, y) = at(l);
            with(|a| {
                if which == Which::Panel {
                    a.panel.pressed = a.panel.hit(x, y);
                    a.win.as_mut().unwrap().dirty = true;
                    if let Some(Item::Slide(s)) = a.panel.pressed {
                        a.slide(s, x);
                    }
                    SetCapture(h);
                }
            });
            return 0;
        }
        WM_LBUTTONUP => {
            let (x, y) = at(l);
            ReleaseCapture();
            with(|a| match which {
                Which::Panel => {
                    let p = a.panel.pressed.take();
                    a.win.as_mut().unwrap().dirty = true;
                    if let Some(p) = p.filter(|p| a.panel.hit(x, y) == Some(*p)) {
                        a.panel_click(p);
                    }
                }
                Which::Advent => match advent::hit(x, y) {
                    Some(advent::Hit::Close) => a.close_advent(),
                    Some(d) => a.advent_click(d),
                    None => {}
                },
            });
            return 0;
        }
        // Double-clic sur l'en-tête : ne rien agrandir.
        WM_NCLBUTTONDBLCLK => return 0,
        WM_KEYDOWN if w == VK_ESCAPE as usize => {
            with(|a| match which {
                Which::Panel => a.close_panel(),
                Which::Advent => a.close_advent(),
            });
            return 0;
        }
        WM_CLOSE => {
            with(|a| match which {
                Which::Panel => a.close_panel(),
                Which::Advent => a.close_advent(),
            });
            return 0;
        }
        WM_DPICHANGED | WM_EXITSIZEMOVE => {
            // Changement d'écran : on redessine à la bonne échelle.
            with(|a| {
                let (lw, lh) = match which {
                    Which::Panel => (panel::W, panel::H),
                    Which::Advent => (advent::W, advent::H),
                };
                let (lw, lh) = (lw + 2.0 * panel::M, lh + 2.0 * panel::M);
                let r = winrect(Wnd(h as isize));
                let Some(mo) = monitor_of(&a.scene, (r.l + r.r) / 2, (r.t + r.b) / 2).copied() else { return };
                let dpi = GetDpiForWindow(h).max(96) as f32 / 96.0;
                let s = dpi.max(mo.scale).min(mo.rect.h() as f32 * 0.96 / lh).min(mo.rect.w() as f32 / lw);
                let p = match which {
                    Which::Panel => a.win.as_mut().unwrap(),
                    Which::Advent => &mut a.advent.as_mut().unwrap().p,
                };
                if (p.scale - s).abs() > 0.01 && (s > p.scale || m == WM_DPICHANGED) {
                    p.scale = s;
                    p.dirty = true;
                    SetWindowLongPtrW(h, GWLP_USERDATA, (panel::M * s) as isize);
                    if which == Which::Advent {
                        let v = a.advent.as_mut().unwrap();
                        v.bg = advent::background(s);
                    }
                }
            });
            return 0;
        }
        WM_SIZE | WM_ACTIVATE => {
            with(|a| match which {
                Which::Panel => a.win.as_mut().unwrap().dirty = true,
                Which::Advent => a.advent.as_mut().unwrap().p.dirty = true,
            });
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

unsafe extern "system" fn battle_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_LBUTTONDOWN => {
            let (x, y) = cursor_pos();
            with(|a| {
                let _ = a.tx.send(overlay::Cmd::Throw(x as f32, y as f32));
            });
            return 0;
        }
        WM_RBUTTONUP => {
            with(|a| a.end_battle());
            return 0;
        }
        WM_KEYDOWN if w == VK_ESCAPE as usize => {
            with(|a| a.end_battle());
            return 0;
        }
        WM_SETCURSOR => {
            if let Some(c) = with(|a| a.battle_cursor) {
                if !c.is_null() {
                    SetCursor(c);
                    return 1;
                }
            }
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}

unsafe extern "system" fn ghost_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}

// ---------------------------------------------------------------- démarrage

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |s: &str| args.iter().any(|a| a == s);
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let name = wide("Local\\WinterWindowsNoel");
        CreateMutexW(null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Déjà lancé : on ouvre le panneau de l'instance existante.
            let c = wide("WinterMain");
            let w = FindWindowW(c.as_ptr(), null());
            if !w.is_null() {
                let mut pid = 0;
                GetWindowThreadProcessId(w, &mut pid);
                AllowSetForegroundWindow(pid);
                PostMessageW(w, if has("--quitter") { WM_QUIT_ALL } else { WM_SHOW }, 0, 0);
            }
            return;
        }
        if has("--quitter") {
            return;
        }
        SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
    }
    let path = system::data_dir().join("config.json");
    let cfg = Config::load(&path);

    // En cas de plantage, Windows ne doit pas garder nos curseurs.
    let log = system::data_dir().join("erreur.txt");
    std::panic::set_hook(Box::new(move |i| {
        system::set_cursors(false);
        let _ = std::fs::write(&log, format!("Winter Windows {}\n{i}\n", env!("CARGO_PKG_VERSION")));
    }));

    register("WinterMain", Some(main_proc), IDC_ARROW, 0);
    register("WinterDecor", Some(decor_proc), IDC_HAND, CS_DBLCLKS);
    register("WinterPanel", Some(popup_proc), IDC_ARROW, 0);
    register("WinterAdvent", Some(popup_proc), IDC_ARROW, 0);
    register("WinterBattle", Some(battle_proc), IDC_CROSS, 0);
    register("WinterGhost", Some(ghost_proc), IDC_ARROW, 0);

    unsafe {
        let (c, t) = (wide("WinterMain"), wide("Winter Windows"));
        let main = Wnd(CreateWindowExW(WS_EX_TOOLWINDOW, c.as_ptr(), t.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance(), null()) as isize);
        let (tx, rx) = channel();
        let (au, arx) = channel();
        let (p, eco, hf, vol) = (cfg.params(), cfg.eco, cfg.hide_fullscreen, cfg.volume);
        let anim = std::thread::Builder::new().name("neige".into()).spawn(move || overlay::run(rx, main, p, eco, hf));
        let _ = std::thread::Builder::new().name("audio".into()).spawn(move || audio::run(arx, main, vol));

        let (music, first, wall, song) = (cfg.music, cfg.first_run, cfg.wallpaper, cfg.song);
        let decors = cfg.decors.clone();
        let (y, mo, d, ..) = system::now();
        let mut app = App {
            main,
            panel: Panel::new(),
            path,
            save_in: None,
            tx,
            au,
            win: None,
            advent: None,
            decors: Vec::new(),
            bubbles: Vec::new(),
            frost: Vec::new(),
            frost_for: Vec::new(),
            cache: HashMap::new(),
            cache_px: 0,
            scratch: Scratch::default(),
            scene: Scene { wins: Vec::new(), monitors: overlay::monitors() },
            battle: None,
            battle_cursor: system::snowball_cursor(),
            hidden: false,
            rng: Rng::new((main.0 as u32) ^ (y as u32 * 372 + mo * 31 + d)),
            last: Instant::now(),
            clock: 0.0,
            minute: 99,
            cd: Countdown::for_date(y, mo, d),
            icon: LoadImageW(instance(), 1 as _, IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), 0) as HICON,
            taskbar_msg: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            restored: false,
            hinted: false,
            lift: 0.0,
            cfg,
        };
        app.panel.autostart = system::autostart();
        if app.panel.autostart {
            // L'exe a pu être déplacé depuis.
            system::set_autostart(true);
        }
        app.panel.playing = music;
        for mut c in decors {
            // Un écran débranché ne doit pas emporter ses décorations.
            if !app.scene.monitors.iter().any(|m| m.rect.contains(c.x, c.y - 4)) {
                if let Some(m) = app.scene.monitors.first() {
                    c.x = c.x.clamp(m.rect.l + 60, m.rect.r - 60);
                    c.y = c.y.clamp(m.rect.t + 100, m.rect.b - 60);
                }
            }
            let falls = app.cfg.gravity && !c.kind.info().hanging;
            app.spawn(c, if falls { State::Fall } else { State::Fixed }, None);
        }
        if app.cfg.cursor {
            system::set_cursors(true);
        }
        if wall {
            app.set_wallpaper(true);
        }
        if music {
            let _ = app.au.send(audio::Cmd::Play(song));
        }
        app.tray(true);
        APP.with(|a| *a.borrow_mut() = Some(app));

        RegisterHotKey(main.h(), HK_HIDE, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'N' as u32);
        RegisterHotKey(main.h(), HK_BATTLE, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'B' as u32);
        SetTimer(main.h(), 1, 15, None);
        if first || !has("--discret") {
            PostMessageW(main.h(), WM_SHOW, 0, 0);
        }

        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        // Arrêt : on attend que l'animation ait rangé ses fenêtres.
        with(|a| a.restore());
        if let Ok(t) = anim {
            let _ = t.join();
        }
    }
}
