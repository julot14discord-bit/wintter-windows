//! Petite surcouche de tiny-skia pour dessiner les illustrations vectorielles.

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path,
    PathBuilder, Pixmap, Point, RadialGradient, Shader, SpreadMode, Stroke, Transform,
};

#[derive(Clone)]
pub enum Fill {
    Solid(u32, f32),
    Lin([f32; 4], Vec<(f32, u32, f32)>),
    Rad([f32; 3], Vec<(f32, u32, f32)>),
}

/// Couleur opaque 0xRRGGBB.
pub fn rgb(c: u32) -> Fill {
    Fill::Solid(c, 1.0)
}
pub fn rgba(c: u32, a: f32) -> Fill {
    Fill::Solid(c, a)
}
/// Dégradé linéaire opaque.
pub fn lin(x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, u32)]) -> Fill {
    Fill::Lin([x0, y0, x1, y1], stops.iter().map(|s| (s.0, s.1, 1.0)).collect())
}
pub fn lina(x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, u32, f32)]) -> Fill {
    Fill::Lin([x0, y0, x1, y1], stops.to_vec())
}
/// Dégradé radial opaque.
pub fn rad(cx: f32, cy: f32, r: f32, stops: &[(f32, u32)]) -> Fill {
    Fill::Rad([cx, cy, r], stops.iter().map(|s| (s.0, s.1, 1.0)).collect())
}
pub fn rada(cx: f32, cy: f32, r: f32, stops: &[(f32, u32, f32)]) -> Fill {
    Fill::Rad([cx, cy, r], stops.to_vec())
}

fn color(c: u32, a: f32) -> Color {
    Color::from_rgba(
        ((c >> 16) & 255) as f32 / 255.0,
        ((c >> 8) & 255) as f32 / 255.0,
        (c & 255) as f32 / 255.0,
        a.clamp(0.0, 1.0),
    )
    .unwrap_or(Color::TRANSPARENT)
}

pub struct Canvas {
    pub pm: Pixmap,
    pub ts: Transform,
    pub alpha: f32,
    clip: Option<Mask>,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Canvas {
            pm: Pixmap::new(w.max(1), h.max(1)).expect("pixmap"),
            ts: Transform::identity(),
            alpha: 1.0,
            clip: None,
        }
    }

    /// Canevas où une unité vaut `scale` pixels.
    pub fn scaled(w: f32, h: f32, scale: f32) -> Self {
        let mut c = Canvas::new((w * scale).ceil() as u32, (h * scale).ceil() as u32);
        c.ts = Transform::from_scale(scale, scale);
        c
    }

    fn paint(&self, f: &Fill) -> Paint<'static> {
        let stops = |s: &Vec<(f32, u32, f32)>| {
            s.iter()
                .map(|&(p, c, a)| GradientStop::new(p, color(c, a * self.alpha)))
                .collect::<Vec<_>>()
        };
        let shader = match f {
            Fill::Solid(c, a) => Shader::SolidColor(color(*c, a * self.alpha)),
            Fill::Lin([x0, y0, x1, y1], s) => LinearGradient::new(
                Point::from_xy(*x0, *y0),
                Point::from_xy(*x1, *y1),
                stops(s),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap_or(Shader::SolidColor(color(s[0].1, s[0].2 * self.alpha))),
            Fill::Rad([cx, cy, r], s) => RadialGradient::new(
                Point::from_xy(*cx, *cy),
                Point::from_xy(*cx, *cy),
                *r,
                stops(s),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap_or(Shader::SolidColor(color(s[0].1, s[0].2 * self.alpha))),
        };
        Paint { shader, anti_alias: true, ..Default::default() }
    }

    pub fn fill(&mut self, p: &Path, f: &Fill) {
        let paint = self.paint(f);
        self.pm.fill_path(p, &paint, FillRule::Winding, self.ts, self.clip.as_ref());
    }

    pub fn stroke(&mut self, p: &Path, f: &Fill, width: f32) {
        let paint = self.paint(f);
        let st = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.pm.stroke_path(p, &paint, &st, self.ts, self.clip.as_ref());
    }

    pub fn path(&mut self, d: &str, f: Fill) {
        if let Some(p) = svg(d) {
            self.fill(&p, &f);
        }
    }
    pub fn line(&mut self, d: &str, f: Fill, width: f32) {
        if let Some(p) = svg(d) {
            self.stroke(&p, &f, width);
        }
    }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, f: Fill) {
        self.ellipse(x, y, r, r, f);
    }
    pub fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, f: Fill) {
        if let Some(p) = ellipse(x, y, rx, ry) {
            self.fill(&p, &f);
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, f: Fill) {
        if let Some(r) = tiny_skia::Rect::from_xywh(x, y, w, h) {
            self.fill(&PathBuilder::from_rect(r), &f);
        }
    }
    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, f: Fill) {
        if let Some(p) = rrect(x, y, w, h, r) {
            self.fill(&p, &f);
        }
    }
    pub fn rrect_line(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, f: Fill, width: f32) {
        if let Some(p) = rrect(x, y, w, h, r) {
            self.stroke(&p, &f, width);
        }
    }
    /// Halo lumineux.
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: u32, a: f32) {
        self.circle(x, y, r, rada(x, y, r, &[(0.0, c, a), (0.25, c, a * 0.56), (0.5, c, a * 0.23), (0.75, c, a * 0.06), (1.0, c, 0.0)]));
    }
    /// Ombre de contact au sol.
    pub fn shadow(&mut self, x: f32, y: f32, rx: f32, ry: f32) {
        self.with(Transform::from_row(1.0, 0.0, 0.0, ry / rx, x, y), |cv| {
            cv.circle(0.0, 0.0, rx, rada(0.0, 0.0, rx, &[(0.0, 0x0a1420, 0.42), (0.55, 0x0a1420, 0.26), (1.0, 0x0a1420, 0.0)]));
        });
    }

    /// Étoile à `n` branches.
    pub fn star(&mut self, x: f32, y: f32, r: f32, inner: f32, n: usize, rot: f32, f: Fill) {
        let mut pb = PathBuilder::new();
        for i in 0..n * 2 {
            let a = rot + std::f32::consts::PI * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
            let q = if i % 2 == 0 { r } else { inner };
            let (px, py) = (x + a.cos() * q, y + a.sin() * q);
            if i == 0 {
                pb.move_to(px, py)
            } else {
                pb.line_to(px, py)
            }
        }
        pb.close();
        if let Some(p) = pb.finish() {
            self.fill(&p, &f);
        }
    }

    /// Flocon à six branches.
    pub fn flake(&mut self, x: f32, y: f32, r: f32, rot: f32, f: Fill, w: f32) {
        let mut pb = PathBuilder::new();
        for i in 0..6 {
            let a = rot + i as f32 * std::f32::consts::FRAC_PI_3;
            let (s, c) = a.sin_cos();
            pb.move_to(x, y);
            pb.line_to(x + c * r, y + s * r);
            for (d, l) in [(0.52, 0.3), (0.78, 0.2)] {
                for k in [-1.0f32, 1.0] {
                    let b = a + k * 0.95;
                    pb.move_to(x + c * r * d, y + s * r * d);
                    pb.line_to(x + c * r * d + b.cos() * r * l, y + s * r * d + b.sin() * r * l);
                }
            }
        }
        if let Some(p) = pb.finish() {
            self.stroke(&p, &f, w);
        }
    }

    pub fn with(&mut self, t: Transform, f: impl FnOnce(&mut Canvas)) {
        let old = self.ts;
        self.ts = self.ts.pre_concat(t);
        f(self);
        self.ts = old;
    }
    pub fn at(&mut self, x: f32, y: f32, f: impl FnOnce(&mut Canvas)) {
        self.with(Transform::from_translate(x, y), f)
    }
    /// Rotation (en degrés) autour d'un point.
    pub fn rot(&mut self, deg: f32, x: f32, y: f32, f: impl FnOnce(&mut Canvas)) {
        self.with(Transform::from_rotate_at(deg, x, y), f)
    }
    pub fn scale_at(&mut self, sx: f32, sy: f32, x: f32, y: f32, f: impl FnOnce(&mut Canvas)) {
        self.with(
            Transform::from_translate(x, y).pre_scale(sx, sy).pre_translate(-x, -y),
            f,
        )
    }
    pub fn fade(&mut self, a: f32, f: impl FnOnce(&mut Canvas)) {
        let old = self.alpha;
        self.alpha *= a;
        f(self);
        self.alpha = old;
    }

    /// Restreint le dessin à l'intérieur du tracé.
    pub fn clip(&mut self, p: &Path, f: impl FnOnce(&mut Canvas)) {
        let mut m = Mask::new(self.pm.width(), self.pm.height()).expect("mask");
        m.fill_path(p, FillRule::Winding, true, self.ts);
        let old = self.clip.replace(m);
        f(self);
        self.clip = old;
    }

    pub fn sprite(&self) -> crate::gfx::Sprite {
        crate::gfx::Sprite::from_pixmap(&self.pm)
    }

    /// Colle un sprite BGRA à la position (en pixels réels), sans transformation.
    pub fn paste(&mut self, s: &crate::gfx::Sprite, x0: i32, y0: i32, alpha: f32) {
        let (w, h) = (self.pm.width() as i32, self.pm.height() as i32);
        let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        let data = self.pm.data_mut();
        for y in y0.max(0)..(y0 + s.h).min(h) {
            for x in x0.max(0)..(x0 + s.w).min(w) {
                let p = s.px[((y - y0) * s.w + x - x0) as usize];
                if p == 0 {
                    continue;
                }
                let p = crate::gfx::scale_px(p, a);
                let i = ((y * w + x) * 4) as usize;
                let d = u32::from_le_bytes([data[i + 2], data[i + 1], data[i], data[i + 3]]);
                let o = crate::gfx::over(d, p).to_le_bytes();
                data[i..i + 4].copy_from_slice(&[o[2], o[1], o[0], o[3]]);
            }
        }
    }
}

pub fn ellipse(x: f32, y: f32, rx: f32, ry: f32) -> Option<Path> {
    PathBuilder::from_oval(tiny_skia::Rect::from_xywh(x - rx, y - ry, rx * 2.0, ry * 2.0)?)
}

pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = r * 0.5523;
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

/// Contour d'un tracé épaissi (pour s'en servir de masque).
pub fn thick(d: &str, width: f32) -> Option<Path> {
    let st = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    svg(d)?.stroke(&st, 4.0)
}

/// Analyse un sous-ensemble des chemins SVG : M L H V C Q Z (absolus et relatifs).
pub fn svg(d: &str) -> Option<Path> {
    let b = d.as_bytes();
    let mut i = 0;
    let mut pb = PathBuilder::new();
    let (mut x, mut y, mut sx, mut sy) = (0f32, 0f32, 0f32, 0f32);
    let mut cmd = b'M';
    let num = |i: &mut usize| -> Option<f32> {
        while *i < b.len() && (b[*i].is_ascii_whitespace() || b[*i] == b',') {
            *i += 1;
        }
        let s = *i;
        if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
            *i += 1;
        }
        let mut dot = false;
        while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !dot)) {
            dot |= b[*i] == b'.';
            *i += 1;
        }
        d[s..*i].parse().ok()
    };
    loop {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b',') {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                pb.close();
                x = sx;
                y = sy;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                x = ox + num(&mut i)?;
                y = oy + num(&mut i)?;
                sx = x;
                sy = y;
                pb.move_to(x, y);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                x = ox + num(&mut i)?;
                y = oy + num(&mut i)?;
                pb.line_to(x, y);
            }
            b'H' => {
                x = ox + num(&mut i)?;
                pb.line_to(x, y);
            }
            b'V' => {
                y = oy + num(&mut i)?;
                pb.line_to(x, y);
            }
            b'C' => {
                let c = [num(&mut i)?, num(&mut i)?, num(&mut i)?, num(&mut i)?, num(&mut i)?, num(&mut i)?];
                pb.cubic_to(ox + c[0], oy + c[1], ox + c[2], oy + c[3], ox + c[4], oy + c[5]);
                x = ox + c[4];
                y = oy + c[5];
            }
            b'Q' => {
                let c = [num(&mut i)?, num(&mut i)?, num(&mut i)?, num(&mut i)?];
                pb.quad_to(ox + c[0], oy + c[1], ox + c[2], oy + c[3]);
                x = ox + c[2];
                y = oy + c[3];
            }
            _ => return None,
        }
    }
    pb.finish()
}
