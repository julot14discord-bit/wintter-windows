//! Fenêtre de réglages « L'atelier de Noël » : mise en page, dessin et
//! détection de ce que la souris vise.

use crate::art::*;
use crate::canvas::*;
use crate::config::Config;
use crate::gfx::{hash, Sprite};
use crate::text::{wrap, Align, Font};

pub const W: f32 = 980.0;
pub const H: f32 = 744.0;
/// Marge autour de la carte pour l'ombre.
pub const M: f32 = 18.0;
const HEAD: f32 = 104.0;

pub const PAPER: u32 = 0xfbf4e6;
pub const PAPER2: u32 = 0xf2e6cf;
pub const INK: u32 = 0x3a2620;
pub const INK2: u32 = 0x7d6757;
pub const RED: u32 = 0xb71f2d;
pub const PINE: u32 = 0x1d5c3d;
pub const GOLD: u32 = 0xe3ac3c;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flag {
    Snow,
    Pile,
    Icicles,
    Frost,
    Garland,
    WindowLights,
    Santa,
    Train,
    Cursor,
    Trail,
    Wallpaper,
    Gravity,
    Sounds,
    HideFullscreen,
    Eco,
    Autostart,
}

pub const FLAGS: [(Flag, &str); 16] = [
    (Flag::Snow, "Neige qui tombe"),
    (Flag::Pile, "Neige sur les fenêtres"),
    (Flag::Icicles, "Glaçons"),
    (Flag::Frost, "Givre dans les coins"),
    (Flag::Garland, "Guirlande en haut d'écran"),
    (Flag::WindowLights, "Fenêtre active illuminée"),
    (Flag::Santa, "Traîneau du Père Noël"),
    (Flag::Train, "Petit train"),
    (Flag::Cursor, "Curseur bonnet de Noël"),
    (Flag::Trail, "Poussière d'étoiles"),
    (Flag::Wallpaper, "Fond d'écran de Noël"),
    (Flag::Gravity, "Objets soumis à la gravité"),
    (Flag::Sounds, "Bruitages"),
    (Flag::HideFullscreen, "Pause en plein écran"),
    (Flag::Eco, "Mode économe"),
    (Flag::Autostart, "Lancer avec Windows"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slide {
    Amount,
    Wind,
    Height,
    Volume,
}

const SLIDES: [(Slide, &str); 4] = [
    (Slide::Amount, "Flocons"),
    (Slide::Wind, "Vent"),
    (Slide::Height, "Épaisseur"),
    (Slide::Volume, "Volume"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    Drag,
    Close,
    Add(Kind),
    Flag(Flag),
    Slide(Slide),
    Play,
    Next,
    Santa,
    Battle,
    Fireworks,
    Advent,
    AllOn,
    Clear,
}

const BUTTONS: [(Item, &str, f32); 6] = [
    (Item::AllOn, "Noël total !", 136.0),
    (Item::Santa, "Appeler le Père Noël", 180.0),
    (Item::Battle, "Bataille de neige", 156.0),
    (Item::Fireworks, "Feu d'artifice", 134.0),
    (Item::Advent, "Calendrier de l'Avent", 184.0),
    (Item::Clear, "Tout ranger", 112.0),
];

#[derive(Clone, Copy)]
struct Zone {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    item: Item,
}

pub struct Panel {
    zones: Vec<Zone>,
    pub hover: Option<Item>,
    pub pressed: Option<Item>,
    pub autostart: bool,
    pub playing: bool,
    cache: Option<(f32, String, Sprite)>,
    pub t: f32,
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

const GX: f32 = 24.0;
const GY: f32 = HEAD + 50.0;
const TW: f32 = 128.0;
const TH: f32 = 97.0;
const GAP: f32 = 6.0;
const OPT_Y: f32 = GY + 3.0 * (TH + GAP) + 12.0;

impl Panel {
    pub fn new() -> Self {
        let mut z = Vec::new();
        z.push(Zone { x: W - 50.0, y: 14.0, w: 36.0, h: 36.0, item: Item::Close });
        for (i, k) in KINDS.iter().enumerate() {
            let (c, r) = (i % 7, i / 7);
            z.push(Zone { x: GX + c as f32 * (TW + GAP), y: GY + r as f32 * (TH + GAP), w: TW, h: TH, item: Item::Add(*k) });
        }
        for (i, (f, _)) in FLAGS.iter().enumerate() {
            let (c, r) = (i / 6, i % 6);
            z.push(Zone { x: GX + c as f32 * 224.0, y: OPT_Y + 28.0 + r as f32 * 25.0, w: 218.0, h: 25.0, item: Item::Flag(*f) });
        }
        for (i, (s, _)) in SLIDES.iter().enumerate() {
            z.push(Zone { x: 786.0, y: OPT_Y + 28.0 + i as f32 * 25.0, w: 168.0, h: 25.0, item: Item::Slide(*s) });
        }
        z.push(Zone { x: 704.0, y: OPT_Y + 137.0, w: 36.0, h: 36.0, item: Item::Play });
        z.push(Zone { x: 920.0, y: OPT_Y + 140.0, w: 30.0, h: 30.0, item: Item::Next });
        let mut x = GX;
        for (it, _, w) in BUTTONS {
            z.push(Zone { x, y: H - 78.0, w, h: 36.0, item: it });
            x += w + 6.0;
        }
        z.push(Zone { x: 0.0, y: 0.0, w: W, h: HEAD, item: Item::Drag });
        Panel { zones: z, hover: None, pressed: None, autostart: false, playing: false, cache: None, t: 0.0 }
    }

    /// Élément sous la souris, en coordonnées logiques de la fenêtre.
    pub fn hit(&self, x: f32, y: f32) -> Option<Item> {
        let (x, y) = (x - M, y - M);
        self.zones.iter().find(|z| x >= z.x && x < z.x + z.w && y >= z.y && y < z.y + z.h).map(|z| z.item)
    }

    /// Valeur 0..1 d'un curseur pour une position de souris.
    pub fn slide_value(&self, s: Slide, x: f32) -> f32 {
        let z = self.zone(Item::Slide(s));
        ((x - M - z.x - 9.0) / (z.w - 18.0)).clamp(0.0, 1.0)
    }

    fn zone(&self, i: Item) -> Zone {
        *self.zones.iter().find(|z| z.item == i).expect("zone")
    }

    fn flag(&self, c: &Config, f: Flag) -> bool {
        match f {
            Flag::Snow => c.snow,
            Flag::Pile => c.pile,
            Flag::Icicles => c.icicles,
            Flag::Frost => c.frost,
            Flag::Garland => c.garland,
            Flag::WindowLights => c.window_lights,
            Flag::Santa => c.santa,
            Flag::Train => c.train,
            Flag::Cursor => c.cursor,
            Flag::Trail => c.trail,
            Flag::Wallpaper => c.wallpaper,
            Flag::Gravity => c.gravity,
            Flag::Sounds => c.sounds,
            Flag::HideFullscreen => c.hide_fullscreen,
            Flag::Eco => c.eco,
            Flag::Autostart => self.autostart,
        }
    }

    fn background(&mut self, scale: f32, cd: &Countdown) -> &Sprite {
        let key = format!("{}{}", cd.big, cd.small);
        if self.cache.as_ref().is_none_or(|c| c.0 != scale || c.1 != key) {
            let s = draw_background(scale, cd);
            self.cache = Some((scale, key, s));
        }
        &self.cache.as_ref().unwrap().2
    }

    pub fn render(&mut self, scale: f32, c: &Config, cd: &Countdown) -> Sprite {
        let mut cv = Canvas::scaled(W + 2.0 * M, H + 2.0 * M, scale);
        let bg = self.background(scale, cd);
        cv.paste(bg, 0, 0, 1.0);
        cv.ts = cv.ts.pre_translate(M, M);
        let cv = &mut cv;

        // Objet survolé : il s'anime et se soulève
        if let Some(Item::Add(k)) = self.hover {
            let z = self.zone(Item::Add(k));
            cv.rrect(z.x, z.y, z.w, z.h, 10.0, rgb(0xfffdf7));
            cv.rrect_line(z.x + 1.0, z.y + 1.0, z.w - 2.0, z.h - 2.0, 9.0, rgb(PINE), 2.0);
            let down = self.pressed == Some(Item::Add(k));
            thumb(cv, scale, &z, k, self.t.fract(), if down { 0.0 } else { -3.0 }, cd);
        }
        // Interrupteurs
        for (f, label) in FLAGS {
            let z = self.zone(Item::Flag(f));
            let on = self.flag(c, f);
            let hv = self.hover == Some(Item::Flag(f));
            toggle(cv, z.x, z.y + 3.5, on, hv);
            cv.text(Font::Body, 13.6, z.x + 44.0, z.y + 17.6, Align::Left, label, rgb(if on || hv { INK } else { INK2 }));
        }
        // Curseurs
        for (s, _) in SLIDES {
            let z = self.zone(Item::Slide(s));
            let v = match s {
                Slide::Amount => c.amount,
                Slide::Wind => c.wind,
                Slide::Height => c.pile_height,
                Slide::Volume => c.volume,
            };
            let hv = self.hover == Some(Item::Slide(s)) || self.pressed == Some(Item::Slide(s));
            slider(cv, &z, v, hv);
        }
        // Boîte à musique
        let z = self.zone(Item::Play);
        let hv = self.hover == Some(Item::Play);
        cv.circle(z.x + 18.0, z.y + 18.0, 17.0, rgb(if hv { 0x26744e } else { PINE }));
        if self.playing {
            cv.rrect(z.x + 12.0, z.y + 11.0, 4.6, 14.0, 1.4, rgb(PAPER));
            cv.rrect(z.x + 19.6, z.y + 11.0, 4.6, 14.0, 1.4, rgb(PAPER));
        } else {
            cv.path(&format!("M{} {} l13 8 l-13 8 Z", z.x + 13.0, z.y + 10.0), rgb(PAPER));
        }
        let song = crate::music::SONGS[c.song % crate::music::SONGS.len()].title;
        let short = wrap(Font::Bold, 13.4, song, 168.0);
        cv.text(Font::Body, 11.6, 750.0, OPT_Y + 152.0, Align::Left, if self.playing { "En cours de lecture" } else { "Boîte à musique" }, rgb(INK2));
        let mut line = short[0].clone();
        if short.len() > 1 {
            line.push('…');
        }
        cv.text(Font::Bold, 13.4, 750.0, OPT_Y + 168.0, Align::Left, &line, rgb(INK));
        let z = self.zone(Item::Next);
        if self.hover == Some(Item::Next) {
            cv.circle(z.x + 15.0, z.y + 15.0, 15.0, rgb(PAPER2));
        }
        cv.path(&format!("M{} {} l9 6.5 l-9 6.5 Z", z.x + 9.0, z.y + 8.5), rgb(PINE));
        cv.rrect(z.x + 18.4, z.y + 8.5, 3.0, 13.0, 1.0, rgb(PINE));

        // Boutons
        for (it, label, _) in BUTTONS {
            let z = self.zone(it);
            let (hv, dn) = (self.hover == Some(it), self.pressed == Some(it));
            let y = z.y + if dn { 1.5 } else { 0.0 };
            let (base, hi, fg) = match it {
                Item::AllOn => (RED, 0xcf2c3b, 0xfff6e2),
                Item::Clear => (PAPER2, 0xe8d8ba, INK),
                _ => (PINE, 0x26744e, 0xfff6e2),
            };
            if !dn && it != Item::Clear {
                cv.rrect(z.x, z.y + 2.5, z.w, z.h, 9.0, rgba(0x20100a, 0.28));
            }
            cv.rrect(z.x, y, z.w, z.h, 9.0, rgb(if hv { hi } else { base }));
            cv.text(Font::Bold, 14.4, z.x + z.w * 0.5, y + 23.2, Align::Center, label, rgb(fg));
        }
        // Fermer
        let z = self.zone(Item::Close);
        let hv = self.hover == Some(Item::Close);
        cv.circle(z.x + 18.0, z.y + 18.0, 15.0, rgb(if hv { 0xffffff } else { PAPER }));
        cv.line(&format!("M{} {} l10 10 m0 -10 l-10 10", z.x + 13.0, z.y + 13.0), rgb(RED), 2.6);
        cv.sprite()
    }
}

fn thumb(cv: &mut Canvas, scale: f32, z: &Zone, k: Kind, t: f32, dy: f32, cd: &Countdown) {
    let i = k.info();
    let (bw, bh) = (z.w - 24.0, z.h - 32.0);
    let f = (bw / i.w).min(bh / i.h) * scale;
    let s = render_decor(k, 0, f, t, None, cd);
    let ox = (M + z.x + z.w * 0.5) * scale - s.w as f32 * 0.5;
    let oy = (M + z.y + z.h - 23.0 + dy) * scale - s.h as f32;
    cv.paste(&s, ox.round() as i32, oy.round() as i32, 1.0);
    cv.text(Font::Body, 12.2, z.x + z.w * 0.5, z.y + z.h - 8.5, Align::Center, i.name, rgb(INK));
}

fn stripes(cv: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    let mut u = x - h;
    while u < x + w + h {
        cv.path(&format!("M{u} {} l{h} {} h5 l{} {h} Z", y + h, -h, -h), rgb(0xfff8ee));
        u += 10.0;
    }
}

fn toggle(cv: &mut Canvas, x: f32, y: f32, on: bool, hover: bool) {
    let (w, h) = (34.0, 18.0);
    let p = rrect(x, y, w, h, h / 2.0).unwrap();
    if on {
        cv.fill(&p, &rgb(0xd02a38));
        cv.clip(&p, |cv| stripes(cv, x, y, w, h));
        cv.stroke(&p, &rgb(0x9a1622), 1.2);
    } else {
        cv.fill(&p, &rgb(if hover { 0xd9c8a9 } else { 0xe4d6bc }));
        cv.stroke(&p, &rgb(0xb9a688), 1.2);
    }
    ball(cv, if on { x + w - h / 2.0 } else { x + h / 2.0 }, y + h / 2.0, 7.6);
}

fn ball(cv: &mut Canvas, x: f32, y: f32, r: f32) {
    cv.circle(x, y + 1.0, r + 0.8, rgba(0x20100a, 0.35));
    cv.circle(x, y, r, rad(x - r * 0.3, y - r * 0.35, r * 1.5, &[(0.0, 0xffffff), (0.55, 0xf4f9fd), (1.0, 0xb7cce1)]));
}

fn slider(cv: &mut Canvas, z: &Zone, v: f32, hover: bool) {
    let (x, y, w) = (z.x + 9.0, z.y + 9.5, z.w - 18.0);
    let p = rrect(x, y, w, 7.0, 3.5).unwrap();
    cv.fill(&p, &rgb(0xe4d6bc));
    cv.clip(&p, |cv| {
        cv.rect(x, y, (w * v).max(0.1), 7.0, rgb(0xd02a38));
        if v > 0.02 {
            let q = rrect(x, y, w * v, 7.0, 0.0).unwrap();
            cv.clip(&q, |cv| stripes(cv, x, y, w * v, 7.0));
        }
    });
    cv.stroke(&p, &rgb(0xb9a688), 1.0);
    ball(cv, x + w * v, y + 3.5, if hover { 9.6 } else { 8.6 });
}

/// Motifs du tricot : sapin, flocon, renne.
const TREE: [&str; 9] = ["....#....", "...###...", "....#....", "...###...", "..#####..", "...###...", "..#####..", ".#######.", "....#...."];
const FLAKE: [&str; 9] = ["....#....", ".#..#..#.", "..#.#.#..", "...###...", "#########", "...###...", "..#.#.#..", ".#..#..#.", "....#...."];
const DEER: [&str; 9] = ["#.#......", ".##......", "..##.....", ".###.....", "..#######", "..######.", "..#....#.", "..#....#.", "..#....#."];

/// Bandeau en maille façon pull de Noël.
fn knit(cv: &mut Canvas, w: f32, h: f32) {
    let (cw, ch) = (6.2, 5.6);
    let cols = (w / cw).ceil() as i32;
    let rows = (h / ch).ceil() as i32 + 1;
    cv.rect(0.0, 0.0, w, h, rgb(0x7f111d));
    for r in 0..rows {
        for c in 0..cols {
            let motif = r - 5;
            let on = match r {
                1 | 17 => c % 4 == 0,
                2 | 16 => c % 2 == 0,
                3 | 15 => c % 4 == 2,
                _ if (0..9).contains(&motif) => {
                    let k = (c / 12) % 3;
                    let x = (c % 12) as usize;
                    let m = [&TREE, &DEER, &FLAKE][k as usize];
                    x < 9 && m[motif as usize].as_bytes()[x] == b'#'
                }
                _ => false,
            };
            let green = (r == 2 || r == 16) && on;
            let n = hash((r * 977 + c) as u32) * 0.10;
            let base = if green { 0x2f8a59 } else if on { 0xfff2dc } else { 0xb9202f };
            let (x, y) = (c as f32 * cw, r as f32 * ch - 2.0);
            // Une maille : deux brins en V
            let m = cw * 0.5;
            cv.path(&format!("M{x} {y} q{} {} {} {} v{} q{} {} {} {} Z", m * 0.35, 0.6, m, ch * 0.72, ch * 0.62, -m * 0.75, -0.5, -m, -ch * 0.75), rgb(base));
            cv.path(&format!("M{} {y} q{} {} {} {} v{} q{} {} {} {} Z", x + cw, -m * 0.35, 0.6, -m, ch * 0.72, ch * 0.62, m * 0.75, -0.5, m, -ch * 0.75), rgb(base));
            cv.path(&format!("M{} {y} q{} {} {} {} v{} q{} {} {} {} Z", x + cw, -m * 0.35, 0.6, -m, ch * 0.72, ch * 0.62, m * 0.75, -0.5, m, -ch * 0.75), rgba(0x3a0008, 0.10 + n));
        }
    }
}

fn draw_background(scale: f32, cd: &Countdown) -> Sprite {
    let mut cv = Canvas::scaled(W + 2.0 * M, H + 2.0 * M, scale);
    cv.ts = cv.ts.pre_translate(M, M);
    let cv = &mut cv;
    for i in 0..9 {
        let e = (9 - i) as f32 * 1.7;
        cv.rrect(-e, -e + 4.0, W + 2.0 * e, H + 2.0 * e - 1.0, 16.0 + e, rgba(0x0a0608, 0.035));
    }
    let card = rrect(0.0, 0.0, W, H, 16.0).unwrap();
    cv.fill(&card, &rgb(PAPER));
    cv.clip(&card, |cv| {
        knit(cv, W, HEAD);
        // Bord-côte crème sous le tricot
        cv.rect(0.0, HEAD - 4.0, W, 8.0, rgb(0xe9d9bb));
        let mut x = 0.0;
        while x < W {
            cv.rrect(x, HEAD - 4.0, 4.4, 8.0, 2.0, rgb(0xfff6e6));
            x += 6.0;
        }
        cv.rect(0.0, H - 30.0, W, 30.0, rgb(PAPER2));
    });
    // Étiquette cousue
    let patch = |cv: &mut Canvas, x: f32, y: f32, w: f32, h: f32| {
        cv.rrect(x, y + 2.0, w, h, 7.0, rgba(0x30060c, 0.45));
        cv.rrect(x, y, w, h, 7.0, rgb(PAPER));
        let mut u = x + 8.0;
        while u < x + w - 10.0 {
            for yy in [y + 5.0, y + h - 5.0] {
                cv.line(&format!("M{u} {yy} h5"), rgb(GOLD), 1.7);
            }
            u += 9.6;
        }
        let mut v = y + 11.0;
        while v < y + h - 12.0 {
            for xx in [x + 5.0, x + w - 5.0] {
                cv.line(&format!("M{xx} {v} v5"), rgb(GOLD), 1.7);
            }
            v += 9.6;
        }
    };
    patch(cv, 24.0, 14.0, 330.0, 74.0);
    cv.text(Font::Display, 39.0, 46.0, 56.0, Align::Left, "Winter Windows", rgb(RED));
    cv.text(Font::Body, 13.4, 47.0, 76.0, Align::Left, "L'atelier de Noël de ton ordinateur", rgb(INK2));
    patch(cv, W - 236.0, 14.0, 170.0, 74.0);
    let s = if cd.big.len() > 5 { 30.0 } else { 36.0 };
    cv.text(Font::Display, s, W - 151.0, 52.0, Align::Center, &cd.big, rgb(RED));
    cv.text(Font::Display, 19.0, W - 151.0, 75.0, Align::Center, &cd.small, rgb(PINE));

    cv.text(Font::Display, 25.0, GX, HEAD + 34.0, Align::Left, "Décore ton bureau", rgb(PINE));
    let tx = GX + crate::text::width(Font::Display, 25.0, "Décore ton bureau") + 14.0;
    cv.text(Font::Body, 13.2, tx, HEAD + 33.0, Align::Left, "Clique pour ajouter un objet, puis glisse-le où tu veux. Clic droit : taille, couleur, promenade… Double-clic : surprise !", rgb(INK2));
    for (i, k) in KINDS.iter().enumerate() {
        let (c, r) = (i % 7, i / 7);
        let z = Zone { x: GX + c as f32 * (TW + GAP), y: GY + r as f32 * (TH + GAP), w: TW, h: TH, item: Item::Add(*k) };
        cv.rrect(z.x, z.y, z.w, z.h, 10.0, rgb(PAPER2));
        thumb(cv, scale, &z, *k, 0.1, 0.0, cd);
    }
    cv.text(Font::Display, 25.0, GX, OPT_Y + 19.0, Align::Left, "Choisis ta magie", rgb(PINE));
    cv.text(Font::Display, 25.0, 704.0, OPT_Y + 19.0, Align::Left, "Règle l'ambiance", rgb(PINE));
    for (i, (_, label)) in SLIDES.iter().enumerate() {
        cv.text(Font::Body, 13.6, 704.0, OPT_Y + 45.6 + i as f32 * 25.0, Align::Left, label, rgb(INK));
    }
    cv.text(
        Font::Body, 12.8, W * 0.5, H - 10.5, Align::Center,
        "Ferme cette fenêtre, la magie continue : l'icône reste près de l'horloge.   Ctrl + Alt + N : tout cacher ou montrer.",
        rgb(INK2),
    );
    cv.sprite()
}

/// Bulle de dialogue d'un objet ; la pointe est en bas au centre.
pub fn bubble(scale: f32, msg: &str) -> Sprite {
    let lines = wrap(Font::Bold, 15.0, msg, 230.0);
    let w = lines.iter().map(|l| crate::text::width(Font::Bold, 15.0, l)).fold(60.0, f32::max) + 34.0;
    let h = lines.len() as f32 * 20.0 + 22.0;
    let mut cv = Canvas::scaled(w + 12.0, h + 26.0, scale);
    cv.ts = cv.ts.pre_translate(6.0, 4.0);
    let tail = format!("M{} {} L{} {} L{} {} Z", w * 0.5 - 10.0, h - 3.0, w * 0.5 + 10.0, h - 3.0, w * 0.5, h + 13.0);
    cv.at(0.0, 2.5, |cv| {
        cv.rrect(0.0, 0.0, w, h, 13.0, rgba(0x20100a, 0.3));
        cv.path(&tail, rgba(0x20100a, 0.3));
    });
    cv.rrect(0.0, 0.0, w, h, 13.0, rgb(RED));
    cv.path(&tail, rgb(RED));
    cv.rrect(2.2, 2.2, w - 4.4, h - 4.4, 11.0, rgb(0xfffaf0));
    cv.at(0.0, -4.0, |cv| cv.path(&tail, rgb(0xfffaf0)));
    for (i, l) in lines.iter().enumerate() {
        cv.text(Font::Bold, 15.0, w * 0.5, 26.0 + i as f32 * 20.0, Align::Center, l, rgb(INK));
    }
    cv.sprite()
}

/// Consigne affichée en haut de l'écran pendant la bataille de neige.
pub fn battle_banner(scale: f32) -> Sprite {
    let msg = "Clique pour lancer une boule de neige. Échap pour arrêter.";
    let w = crate::text::width(Font::Bold, 17.0, msg) + 44.0;
    let mut cv = Canvas::scaled(w + 8.0, 52.0, scale);
    cv.ts = cv.ts.pre_translate(4.0, 3.0);
    cv.rrect(0.0, 2.5, w, 42.0, 21.0, rgba(0x20100a, 0.3));
    cv.rrect(0.0, 0.0, w, 42.0, 21.0, rgb(RED));
    cv.text(Font::Bold, 17.0, w * 0.5, 27.0, Align::Center, msg, rgb(0xfff6e2));
    cv.sprite()
}

/// Calendrier de l'Avent.
pub mod advent {
    use super::*;
    use crate::words::ADVENT;

    pub const W: f32 = 860.0;
    pub const H: f32 = 640.0;
    const COLS: usize = 6;
    const X0: f32 = 40.0;
    const Y0: f32 = 86.0;
    const CW: f32 = 122.0;
    const CH: f32 = 106.0;
    const G: f32 = 9.6;
    const ORDER: [u8; 24] = [14, 3, 21, 8, 17, 6, 11, 24, 1, 19, 5, 13, 9, 16, 22, 2, 12, 20, 4, 18, 7, 15, 23, 10];

    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Hit {
        Day(u8),
        Close,
        Drag,
    }

    fn cell(i: usize) -> (f32, f32) {
        (X0 + (i % COLS) as f32 * (CW + G), Y0 + (i / COLS) as f32 * (CH + G))
    }

    pub fn hit(x: f32, y: f32) -> Option<Hit> {
        let (x, y) = (x - M, y - M);
        if x > super::advent::W - 54.0 && x < super::advent::W - 14.0 && y > 14.0 && y < 54.0 {
            return Some(Hit::Close);
        }
        for i in 0..24 {
            let (cx, cy) = cell(i);
            if x >= cx && x < cx + CW && y >= cy && y < cy + CH {
                return Some(Hit::Day(ORDER[i]));
            }
        }
        ((0.0..super::advent::W).contains(&x) && (0.0..super::advent::H).contains(&y)).then_some(Hit::Drag)
    }

    pub struct View<'a> {
        pub year: i32,
        pub opened: &'a [u8],
        pub hover: Option<Hit>,
        pub message: &'a str,
        pub available: &'a dyn Fn(u8) -> bool,
        /// Case qui tremble parce qu'il est trop tôt.
        pub shake: Option<(u8, f32)>,
    }

    /// Fond du calendrier, à garder en mémoire entre deux dessins.
    pub fn background(scale: f32) -> Sprite {
        let (w, h) = (super::advent::W, super::advent::H);
        let mut cv = Canvas::scaled(w + 2.0 * M, h + 2.0 * M, scale);
        cv.ts = cv.ts.pre_translate(M, M);
        for i in 0..9 {
            let e = (9 - i) as f32 * 1.7;
            cv.rrect(-e, -e + 4.0, w + 2.0 * e, h + 2.0 * e - 1.0, 16.0 + e, rgba(0x0a0608, 0.035));
        }
        let wall = wallpaper((w * scale).ceil() as u32, (h * scale).ceil() as u32).sprite();
        let mut art = cv.sprite();
        let card = {
            let mut m = Canvas::scaled(w + 2.0 * M, h + 2.0 * M, scale);
            m.ts = m.ts.pre_translate(M, M);
            m.rrect(0.0, 0.0, w, h, 16.0, rgb(0xffffff));
            m.sprite()
        };
        let o = (M * scale).round() as i32;
        for y in 0..wall.h {
            for x in 0..wall.w {
                let (dx, dy) = (x + o, y + o);
                if dx < art.w && dy < art.h {
                    let i = (dy * art.w + dx) as usize;
                    let a = card.px[i] >> 24;
                    if a > 0 {
                        art.px[i] = crate::gfx::over(art.px[i], crate::gfx::scale_px(wall.px[(y * wall.w + x) as usize], a));
                    }
                }
            }
        }
        art
    }

    pub fn render(scale: f32, bg: &Sprite, v: &View) -> Sprite {
        let (w, h) = (super::advent::W, super::advent::H);
        let mut cv = Canvas::scaled(w + 2.0 * M, h + 2.0 * M, scale);
        cv.paste(bg, 0, 0, 1.0);
        cv.ts = cv.ts.pre_translate(M, M);
        let cv = &mut cv;
        cv.rrect_line(2.0, 2.0, w - 4.0, h - 4.0, 14.0, rgb(GOLD), 3.0);
        cv.text(Font::Display, 42.0, 42.0, 59.0, Align::Left, &format!("Calendrier de l'Avent {}", v.year), rgba(0x07122b, 0.6));
        cv.text(Font::Display, 42.0, 40.0, 57.0, Align::Left, &format!("Calendrier de l'Avent {}", v.year), rgb(0xfff2dc));
        let cols = [(RED, 0xfff2dc), (PINE, 0xfff2dc), (0xfbf0dc, RED), (0x1f4478, 0xfff2dc), (GOLD, 0x5a1016)];
        for i in 0..24 {
            let day = ORDER[i];
            let (mut x, y) = cell(i);
            if let Some((d, t)) = v.shake {
                if d == day {
                    x += (t * 42.0).sin() * 5.0 * (1.0 - t * 2.2).max(0.0);
                }
            }
            let open = v.opened.contains(&day);
            let ready = (v.available)(day);
            let hv = v.hover == Some(Hit::Day(day));
            let (bg, fg) = cols[(day as usize * 7 + i) % 5];
            cv.rrect(x + 1.0, y + 3.0, CW, CH, 8.0, rgba(0x050a18, 0.45));
            if open {
                cv.rrect(x, y, CW, CH, 8.0, rgb(0x2b1510));
                cv.rrect(x + 3.0, y + 3.0, CW - 6.0, CH - 6.0, 6.0, lin(0.0, y, 0.0, y + CH, &[(0.0, 0x4d2417), (1.0, 0x8a4a24)]));
                cv.glow(x + CW * 0.55, y + CH * 0.55, 50.0, 0xffd98a, 0.55);
                let k = ADVENT[day as usize - 1].1;
                let inf = k.info();
                let f = (82.0 / inf.h).min(84.0 / inf.w) * scale;
                let s = render_decor(k, 0, f, 0.1, None, &Countdown { big: "J-0".into(), small: "Noël".into() });
                cv.paste(&s, ((M + x + CW * 0.56) * scale) as i32 - s.w / 2, ((M + y + CH - 7.0) * scale) as i32 - s.h, 1.0);
                // Volet ouvert, vu de biais
                cv.path(&format!("M{x} {y} l20 7 v{} l-20 7 Z", CH - 14.0), lin(x, 0.0, x + 20.0, 0.0, &[(0.0, bg), (1.0, PAPER)]));
                cv.text(Font::Bold, 11.5, x + CW - 8.0, y + 17.0, Align::Right, &day.to_string(), rgba(0xfff2dc, 0.85));
            } else {
                let lift = if hv && ready { -2.0 } else { 0.0 };
                cv.rrect(x, y + lift, CW, CH, 8.0, rgb(bg));
                if !ready {
                    cv.rrect(x, y + lift, CW, CH, 8.0, rgba(0x07122b, 0.34));
                }
                let mut d = String::new();
                let mut u = 9.0;
                while u < CW - 12.0 {
                    d += &format!("M{} {} h4 M{} {} h4 ", x + u, y + lift + 6.0, x + u, y + lift + CH - 6.0);
                    u += 8.0;
                }
                let mut u = 11.0;
                while u < CH - 12.0 {
                    d += &format!("M{} {} v4 M{} {} v4 ", x + 6.0, y + lift + u, x + CW - 6.0, y + lift + u);
                    u += 8.0;
                }
                cv.line(&d, rgba(fg, 0.5), 1.4);
                cv.text(Font::Display, if day == 24 { 58.0 } else { 47.0 }, x + CW * 0.5, y + lift + CH * 0.5 + 16.0, Align::Center, &day.to_string(), rgba(fg, if ready { 1.0 } else { 0.72 }));
                if hv && ready {
                    cv.rrect_line(x, y + lift, CW, CH, 8.0, rgb(0xffe9b0), 2.4);
                }
            }
        }
        cv.rrect(40.0, h - 84.0, w - 80.0, 58.0, 12.0, rgb(PAPER));
        let l = wrap(Font::Bold, 16.0, v.message, w - 130.0);
        for (i, s) in l.iter().take(2).enumerate() {
            let y = h - 49.5 + (i as f32 - (l.len().min(2) as f32 - 1.0) * 0.5) * 21.0;
            cv.text(Font::Bold, 16.0, w * 0.5, y, Align::Center, s, rgb(INK));
        }
        let hv = v.hover == Some(Hit::Close);
        cv.circle(w - 34.0, 34.0, 15.0, rgb(if hv { 0xffffff } else { PAPER }));
        cv.line(&format!("M{} 29 l10 10 m0 -10 l-10 10", w - 39.0), rgb(RED), 2.6);
        cv.sprite()
    }
}
