//! Texte vectoriel avec les polices embarquées dans l'exe.

use crate::canvas::{Canvas, Fill};
use std::sync::OnceLock;
use tiny_skia::{PathBuilder, Transform};
use ttf_parser::{Face, OutlineBuilder, Tag};

#[derive(Clone, Copy, PartialEq)]
pub enum Font {
    /// Mountains of Christmas : titres et chiffres.
    Display,
    /// Nunito demi-gras : textes d'interface.
    Body,
    /// Nunito gras : libellés importants.
    Bold,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

static DISPLAY: &[u8] = include_bytes!("../assets/fonts/MountainsofChristmas-Bold.ttf");
static NUNITO: &[u8] = include_bytes!("../assets/fonts/Nunito.ttf");

fn face(f: Font) -> &'static Face<'static> {
    static F: OnceLock<[Face<'static>; 3]> = OnceLock::new();
    let all = F.get_or_init(|| {
        let d = Face::parse(DISPLAY, 0).expect("police");
        let mut a = Face::parse(NUNITO, 0).expect("police");
        let mut b = a.clone();
        a.set_variation(Tag::from_bytes(b"wght"), 600.0);
        b.set_variation(Tag::from_bytes(b"wght"), 800.0);
        [d, a, b]
    });
    &all[f as usize]
}

struct Out<'a> {
    pb: &'a mut PathBuilder,
    x: f32,
    s: f32,
}

impl OutlineBuilder for Out<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pb.move_to(self.x + x * self.s, -y * self.s);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.pb.line_to(self.x + x * self.s, -y * self.s);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.pb.quad_to(self.x + a * self.s, -b * self.s, self.x + x * self.s, -y * self.s);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.pb.cubic_to(
            self.x + a * self.s,
            -b * self.s,
            self.x + c * self.s,
            -d * self.s,
            self.x + x * self.s,
            -y * self.s,
        );
    }
    fn close(&mut self) {
        self.pb.close();
    }
}

/// Apostrophe typographique.
fn typo(c: char) -> char {
    if c == '\'' { '’' } else { c }
}

pub fn width(f: Font, size: f32, s: &str) -> f32 {
    let fc = face(f);
    let k = size / fc.units_per_em() as f32;
    s.chars()
        .map(|c| fc.glyph_index(typo(c)).and_then(|g| fc.glyph_hor_advance(g)).unwrap_or(0) as f32 * k)
        .sum()
}

/// Découpe un texte en lignes d'au plus `max` de large.
pub fn wrap(f: Font, size: f32, s: &str, max: f32) -> Vec<String> {
    // La ponctuation double française ne doit pas se retrouver seule à la ligne.
    let s = [" !", " ?", " :", " »", " ;"].iter().fold(s.to_string(), |s, p| s.replace(p, &p.replace(' ', "\u{a0}")));
    let s = s.replace("« ", "«\u{a0}");
    let mut out = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for w in para.split(' ') {
            let t = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
            if width(f, size, &t) > max && !line.is_empty() {
                out.push(std::mem::replace(&mut line, w.to_string()));
            } else {
                line = t;
            }
        }
        out.push(line);
    }
    out
}

impl Canvas {
    pub fn text(&mut self, f: Font, size: f32, x: f32, y: f32, al: Align, s: &str, fill: Fill) {
        let fc = face(f);
        let k = size / fc.units_per_em() as f32;
        let w = if al == Align::Left { 0.0 } else { width(f, size, s) };
        let x0 = match al {
            Align::Left => 0.0,
            Align::Center => -w / 2.0,
            Align::Right => -w,
        };
        let mut pb = PathBuilder::new();
        let mut cx = x0;
        for c in s.chars() {
            if let Some(g) = fc.glyph_index(typo(c)) {
                fc.outline_glyph(g, &mut Out { pb: &mut pb, x: cx, s: k });
                cx += fc.glyph_hor_advance(g).unwrap_or(0) as f32 * k;
            }
        }
        if let Some(p) = pb.finish() {
            self.with(Transform::from_translate(x, y), |cv| cv.fill(&p, &fill));
        }
    }
}
