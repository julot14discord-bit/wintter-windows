//! Tampon de pixels BGRA prémultiplié (le format attendu par UpdateLayeredWindow)
//! et primitives de dessin rapides utilisées à chaque image.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Rect { l, t, r, b }
    }
    pub fn w(&self) -> i32 {
        self.r - self.l
    }
    pub fn h(&self) -> i32 {
        self.b - self.t
    }
    pub fn is_empty(&self) -> bool {
        self.r <= self.l || self.b <= self.t
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub fn intersect(&self, o: &Rect) -> Rect {
        Rect::new(self.l.max(o.l), self.t.max(o.t), self.r.min(o.r), self.b.min(o.b))
    }
    pub fn union(&self, o: &Rect) -> Rect {
        if self.is_empty() {
            return *o;
        }
        if o.is_empty() {
            return *self;
        }
        Rect::new(self.l.min(o.l), self.t.min(o.t), self.r.max(o.r), self.b.max(o.b))
    }
    pub fn covers(&self, o: &Rect) -> bool {
        self.l <= o.l && self.t <= o.t && self.r >= o.r && self.b >= o.b
    }
}

/// Petit générateur pseudo-aléatoire (xorshift), suffisant pour des flocons.
#[derive(Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    pub fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// Valeur dans [0, 1).
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.f() * n as f32) as usize % n.max(1)
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

pub fn hash(mut x: u32) -> f32 {
    x = x.wrapping_mul(0x9E37_79B9);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

/// Bruit 1D lissé dans [0, 1].
pub fn noise1(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    let k = (i as i32) as u32;
    let a = hash(k.wrapping_add(seed.wrapping_mul(7919)));
    let b = hash(k.wrapping_add(1).wrapping_add(seed.wrapping_mul(7919)));
    a + (b - a) * u
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Multiplie les 4 canaux par a/255.
#[inline(always)]
pub fn scale_px(c: u32, a: u32) -> u32 {
    let rb = (c & 0x00ff_00ff) * a + 0x0080_0080;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let ag = ((c >> 8) & 0x00ff_00ff) * a + 0x0080_0080;
    let ag = (ag + ((ag >> 8) & 0x00ff_00ff)) & 0xff00_ff00;
    rb | ag
}

/// Composition « source over » en alpha prémultiplié.
#[inline(always)]
pub fn over(d: u32, s: u32) -> u32 {
    let ia = 255 - (s >> 24);
    if ia == 0 || d == 0 {
        return s;
    }
    s.wrapping_add(scale_px(d, ia))
}

/// Couleur 0xRRGGBB opaque.
pub const fn opaque(rgb: u32) -> u32 {
    0xff00_0000 | rgb
}

#[derive(Clone)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Sprite {
    pub fn empty() -> Self {
        Sprite { w: 0, h: 0, px: Vec::new() }
    }

    pub fn from_pixmap(pm: &tiny_skia::Pixmap) -> Self {
        let px = pm
            .data()
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[2], c[1], c[0], c[3]]))
            .collect();
        Sprite { w: pm.width() as i32, h: pm.height() as i32, px }
    }

    /// Halo lumineux pré-calculé.
    pub fn glow(r: f32, rgb: u32) -> Self {
        let n = (r * 2.0).ceil() as i32 + 1;
        let mut px = vec![0; (n * n) as usize];
        let c = n as f32 * 0.5;
        for y in 0..n {
            for x in 0..n {
                let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
                let k = (1.0 - (dx * dx + dy * dy) / (r * r)).max(0.0);
                px[(y * n + x) as usize] = scale_px(opaque(rgb), (k * k * 255.0) as u32);
            }
        }
        Sprite { w: n, h: n, px }
    }

    pub fn flipped(&self) -> Self {
        let mut px = Vec::with_capacity(self.px.len());
        for row in self.px.chunks_exact(self.w.max(1) as usize) {
            px.extend(row.iter().rev());
        }
        Sprite { w: self.w, h: self.h, px }
    }

    #[inline(always)]
    fn get(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            0
        } else {
            self.px[(y * self.w + x) as usize]
        }
    }

    /// Échantillonnage bilinéaire, coordonnées en pixels du sprite.
    #[inline(always)]
    fn sample(&self, x: f32, y: f32) -> u32 {
        let xf = x.floor();
        let yf = y.floor();
        let (xi, yi) = (xf as i32, yf as i32);
        let fx = ((x - xf) * 255.0) as u32;
        let fy = ((y - yf) * 255.0) as u32;
        let a = self.get(xi, yi);
        let b = self.get(xi + 1, yi);
        let c = self.get(xi, yi + 1);
        let d = self.get(xi + 1, yi + 1);
        if a | b | c | d == 0 {
            return 0;
        }
        let top = scale_px(a, 255 - fx).wrapping_add(scale_px(b, fx));
        let bot = scale_px(c, 255 - fx).wrapping_add(scale_px(d, fx));
        scale_px(top, 255 - fy).wrapping_add(scale_px(bot, fy))
    }
}

/// Surface d'une fenêtre transparente. Mémorise les zones dessinées pour
/// n'effacer que celles-ci à l'image suivante.
pub struct Surface<'a> {
    pub px: &'a mut [u32],
    pub w: i32,
    pub h: i32,
    pub dirty: &'a mut Vec<Rect>,
}

impl<'a> Surface<'a> {
    pub fn clear_dirty(&mut self) -> Rect {
        let mut all = Rect::default();
        let rects = std::mem::take(self.dirty);
        for r in &rects {
            for y in r.t..r.b {
                let o = (y * self.w) as usize;
                self.px[o + r.l as usize..o + r.r as usize].fill(0);
            }
            all = all.union(r);
        }
        *self.dirty = rects;
        self.dirty.clear();
        all
    }

    /// Découpe un rectangle à la surface et le marque comme modifié.
    pub fn touch(&mut self, l: i32, t: i32, r: i32, b: i32) -> Rect {
        let c = Rect::new(l.max(0), t.max(0), r.min(self.w), b.min(self.h));
        if !c.is_empty() {
            self.dirty.push(c);
        }
        c
    }

    #[inline(always)]
    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        let i = (y * self.w + x) as usize;
        self.px[i] = over(self.px[i], c);
    }

    /// Disque antialiasé ; `soft` est la largeur du bord fondu en pixels.
    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, rgb: u32, alpha: f32, soft: f32) {
        let e = r + soft * 0.5 + 0.5;
        let c = self.touch(
            (cx - e).floor() as i32,
            (cy - e).floor() as i32,
            (cx + e).ceil() as i32 + 1,
            (cy + e).ceil() as i32 + 1,
        );
        if c.is_empty() {
            return;
        }
        let col = opaque(rgb);
        let inv = 1.0 / soft.max(0.01);
        for y in c.t..c.b {
            let dy = y as f32 + 0.5 - cy;
            for x in c.l..c.r {
                let dx = x as f32 + 0.5 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = ((r - d) * inv + 0.5).clamp(0.0, 1.0) * alpha;
                if cov > 0.004 {
                    self.put(x, y, scale_px(col, (cov * 255.0) as u32));
                }
            }
        }
    }

    /// Halo lumineux (décroissance douce).
    pub fn glow(&mut self, cx: f32, cy: f32, r: f32, rgb: u32, alpha: f32) {
        let c = self.touch(
            (cx - r).floor() as i32,
            (cy - r).floor() as i32,
            (cx + r).ceil() as i32 + 1,
            (cy + r).ceil() as i32 + 1,
        );
        if c.is_empty() {
            return;
        }
        let col = opaque(rgb);
        let ir2 = 1.0 / (r * r);
        for y in c.t..c.b {
            let dy = y as f32 + 0.5 - cy;
            for x in c.l..c.r {
                let dx = x as f32 + 0.5 - cx;
                let k = 1.0 - (dx * dx + dy * dy) * ir2;
                if k > 0.0 {
                    let a = k * k * alpha * 255.0;
                    if a >= 1.0 {
                        self.put(x, y, scale_px(col, a.min(255.0) as u32));
                    }
                }
            }
        }
    }

    /// Rectangle plein (confettis).
    pub fn fill_rect(&mut self, l: i32, t: i32, r: i32, b: i32, rgb: u32, alpha: f32) {
        let c = self.touch(l, t, r, b);
        let col = scale_px(opaque(rgb), (alpha.clamp(0.0, 1.0) * 255.0) as u32);
        for y in c.t..c.b {
            for x in c.l..c.r {
                self.put(x, y, col);
            }
        }
    }

    /// Copie d'un sprite, coin haut-gauche entier.
    pub fn blit(&mut self, s: &Sprite, x0: i32, y0: i32, alpha: f32) {
        let c = self.touch(x0, y0, x0 + s.w, y0 + s.h);
        if c.is_empty() {
            return;
        }
        let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        for y in c.t..c.b {
            let so = ((y - y0) * s.w + (c.l - x0)) as usize;
            let d_o = (y * self.w + c.l) as usize;
            let n = (c.r - c.l) as usize;
            let src = &s.px[so..so + n];
            let dst = &mut self.px[d_o..d_o + n];
            for (d, &p) in dst.iter_mut().zip(src) {
                if p != 0 {
                    *d = over(*d, if a == 255 { p } else { scale_px(p, a) });
                }
            }
        }
    }

    pub fn blit_center(&mut self, s: &Sprite, cx: f32, cy: f32, alpha: f32) {
        self.blit(s, (cx - s.w as f32 * 0.5).round() as i32, (cy - s.h as f32 * 0.5).round() as i32, alpha);
    }

    /// Sprite centré en (cx, cy) avec rotation, échelle et position sous-pixel.
    pub fn blit_rot(&mut self, s: &Sprite, cx: f32, cy: f32, angle: f32, scale: f32, alpha: f32) {
        if scale <= 0.01 || s.w == 0 {
            return;
        }
        let (sn, cs) = angle.sin_cos();
        let hw = s.w as f32 * 0.5 * scale;
        let hh = s.h as f32 * 0.5 * scale;
        let ex = hw * cs.abs() + hh * sn.abs() + 1.0;
        let ey = hw * sn.abs() + hh * cs.abs() + 1.0;
        let c = self.touch(
            (cx - ex).floor() as i32,
            (cy - ey).floor() as i32,
            (cx + ex).ceil() as i32 + 1,
            (cy + ey).ceil() as i32 + 1,
        );
        if c.is_empty() {
            return;
        }
        let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        let inv = 1.0 / scale;
        let (mx, my) = (s.w as f32 * 0.5 - 0.5, s.h as f32 * 0.5 - 0.5);
        for y in c.t..c.b {
            let dy = y as f32 + 0.5 - cy;
            for x in c.l..c.r {
                let dx = x as f32 + 0.5 - cx;
                let sx = (dx * cs + dy * sn) * inv + mx;
                let sy = (-dx * sn + dy * cs) * inv + my;
                if sx < -1.0 || sy < -1.0 || sx > s.w as f32 || sy > s.h as f32 {
                    continue;
                }
                let p = s.sample(sx, sy);
                if p != 0 {
                    self.put(x, y, if a == 255 { p } else { scale_px(p, a) });
                }
            }
        }
    }
}
