//! Simulation et rendu de tout ce qui bouge à l'écran : flocons, neige
//! accumulée, glaçons, guirlandes, traîneau, train, feux d'artifice...
//!
//! Le module ne connaît pas Windows : on lui donne la liste des fenêtres
//! (de la plus proche à la plus lointaine) et il dessine dans un tampon.

use crate::art;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Win {
    pub id: isize,
    pub rect: Rect,
    /// La neige peut s'y poser (sinon la fenêtre ne fait que masquer).
    pub snow: bool,
    /// Barre des tâches.
    pub taskbar: bool,
    /// Fenêtre au premier plan.
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub rect: Rect,
    pub scale: f32,
    /// Application plein écran : on n'affiche rien.
    pub hidden: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub snow: bool,
    pub amount: f32,
    pub wind: f32,
    pub pile: bool,
    pub pile_height: f32,
    pub icicles: bool,
    pub garland: bool,
    pub window_lights: bool,
    pub santa: bool,
    pub train: bool,
    pub trail: bool,
}

/// Ce que la simulation demande au reste du programme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    SleighStart,
    TrainStart,
    /// Le traîneau lâche un cadeau.
    DropGift(i32, i32),
    Splat,
    Boom,
}

struct Flake {
    x: f32,
    y: f32,
    r: f32,
    vy: f32,
    depth: f32,
    phase: f32,
    freq: f32,
    amp: f32,
    /// -1 : simple point, sinon indice de cristal.
    shape: i8,
    rot: f32,
    vrot: f32,
    lands: bool,
    push: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Pk {
    Powder,
    Clump,
    Spark,
    Star,
    Smoke,
    Confetti,
    Rocket(u32),
}

struct Part {
    k: Pk,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    age: f32,
    life: f32,
    c: u32,
    rot: f32,
}

/// Neige accumulée sur le bord supérieur d'une fenêtre.
struct Pile {
    id: isize,
    rect: Rect,
    cw: f32,
    max: f32,
    h: Vec<f32>,
    vis: Vec<bool>,
    /// Visibilité du bord inférieur (glaçons).
    vis_b: Vec<bool>,
    seed: u32,
    ground: bool,
    active: bool,
    vx: f32,
    vy: f32,
    seen: bool,
    /// Longueur des glaçons, 0..1.
    ice: f32,
}

struct View {
    m: Monitor,
    flakes: Vec<Flake>,
    garland: f32,
}

struct Sleigh {
    mon: usize,
    x: f32,
    y0: f32,
    dir: f32,
    t: f32,
    gifts: Vec<f32>,
}

struct Train {
    mon: usize,
    x: f32,
    dir: f32,
    t: f32,
}

struct Ball {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    t: f32,
    s: f32,
}

struct Splat {
    x: f32,
    y: f32,
    age: f32,
    kind: usize,
    s: f32,
}

/// Sprites préparés pour un facteur d'échelle d'écran donné.
struct Assets {
    scale: f32,
    crystals: Vec<Sprite>,
    bulbs: Vec<Sprite>,
    small_bulbs: Vec<Sprite>,
    glows: Vec<Sprite>,
    small_glows: Vec<Sprite>,
    sleigh: [Vec<Sprite>; 2],
    train: [Vec<Sprite>; 2],
    splats: Vec<Sprite>,
    ball: Sprite,
}

impl Assets {
    fn new(scale: f32) -> Self {
        let both = |v: Vec<Sprite>| {
            let f = v.iter().map(|s| s.flipped()).collect();
            [v, f]
        };
        Assets {
            scale,
            crystals: (0..5).map(|i| art::crystal(22.0 * scale, i)).collect(),
            bulbs: art::BULBS.iter().map(|&c| art::bulb(0.92 * scale, c)).collect(),
            small_bulbs: art::BULBS.iter().map(|&c| art::bulb(0.62 * scale, c)).collect(),
            glows: art::BULBS.iter().map(|&c| Sprite::glow(21.0 * scale, c)).collect(),
            small_glows: art::BULBS.iter().map(|&c| Sprite::glow(15.0 * scale, c)).collect(),
            sleigh: both((0..art::SLEIGH_FRAMES).map(|i| art::sleigh(0.82 * scale, i)).collect()),
            train: both((0..art::TRAIN_FRAMES).map(|i| art::train(0.86 * scale, i)).collect()),
            splats: (0..4).map(|i| art::splat(130.0 * scale, i)).collect(),
            ball: art::snowball(64.0 * scale),
        }
    }
}

pub struct World {
    pub p: Params,
    pub events: Vec<Event>,
    views: Vec<View>,
    wins: Vec<Win>,
    piles: Vec<Pile>,
    parts: Vec<Part>,
    sleigh: Option<Sleigh>,
    train: Option<Train>,
    balls: Vec<Ball>,
    splats: Vec<Splat>,
    assets: Vec<Assets>,
    rng: Rng,
    t: f32,
    next_sleigh: f32,
    next_train: f32,
    want_sleigh: bool,
    want_train: bool,
    cur: (f32, f32),
    cur_v: (f32, f32),
    trail_acc: f32,
    relax: f32,
    fireworks: f32,
    next_rocket: f32,
}

const COL: f32 = 3.0;

impl World {
    pub fn new(p: Params, seed: u32) -> Self {
        World {
            p,
            events: Vec::new(),
            views: Vec::new(),
            wins: Vec::new(),
            piles: Vec::new(),
            parts: Vec::new(),
            sleigh: None,
            train: None,
            balls: Vec::new(),
            splats: Vec::new(),
            assets: Vec::new(),
            rng: Rng::new(seed),
            t: 0.0,
            next_sleigh: 14.0,
            next_train: 40.0,
            want_sleigh: false,
            want_train: false,
            cur: (-9999.0, -9999.0),
            cur_v: (0.0, 0.0),
            trail_acc: 0.0,
            relax: 0.0,
            fireworks: 0.0,
            next_rocket: 0.0,
        }
    }

    pub fn set_monitors(&mut self, ms: &[Monitor]) {
        let same = ms.len() == self.views.len()
            && ms.iter().zip(&self.views).all(|(a, v)| a.rect == v.m.rect && a.scale == v.m.scale);
        if same {
            for (a, v) in ms.iter().zip(&mut self.views) {
                v.m.hidden = a.hidden;
            }
            return;
        }
        self.views = ms.iter().map(|m| View { m: *m, flakes: Vec::new(), garland: 1.0 }).collect();
        self.assets.retain(|a| ms.iter().any(|m| m.scale == a.scale));
        for m in ms {
            if !self.assets.iter().any(|a| a.scale == m.scale) {
                self.assets.push(Assets::new(m.scale));
            }
        }
        self.sleigh = None;
        self.train = None;
    }

    fn asset(&self, scale: f32) -> usize {
        self.assets.iter().position(|a| a.scale == scale).unwrap_or(0)
    }

    pub fn call_santa(&mut self) {
        self.want_sleigh = self.sleigh.is_none();
    }
    pub fn call_train(&mut self) {
        self.want_train = self.train.is_none();
    }
    pub fn fireworks(&mut self, secs: f32) {
        self.fireworks = self.fireworks.max(secs);
    }

    pub fn powder(&mut self, x: f32, y: f32, n: usize) {
        for _ in 0..n {
            let a = self.rng.range(PI, TAU);
            let v = self.rng.range(20.0, 130.0);
            let px = x + self.rng.range(-14.0, 14.0);
            self.part(Pk::Powder, px, y, a.cos() * v, a.sin() * v * 0.6, (0.9, 2.8), (0.5, 1.3), 0xffffff);
        }
    }
    pub fn confetti(&mut self, x: f32, y: f32) {
        const C: [u32; 6] = [0xe2434e, 0x35a061, 0xf0bb42, 0x4b8fdd, 0xffffff, 0xe06a9c];
        for i in 0..70 {
            let a = -PI / 2.0 + self.rng.range(-0.9, 0.9);
            let v = self.rng.range(180.0, 620.0);
            self.part(Pk::Confetti, x, y, a.cos() * v, a.sin() * v, (2.6, 5.0), (1.8, 3.4), C[i % 6]);
        }
        for _ in 0..16 {
            let a = self.rng.f() * TAU;
            let v = self.rng.range(30.0, 220.0);
            self.part(Pk::Star, x, y, a.cos() * v, a.sin() * v - 80.0, (3.0, 6.5), (0.6, 1.4), 0xffe08a);
        }
    }
    /// Lance une boule de neige vers un point de l'écran.
    pub fn throw(&mut self, x: f32, y: f32) {
        let Some(v) = self.views.iter().find(|v| v.m.rect.contains(x as i32, y as i32)) else { return };
        let (r, s) = (v.m.rect, v.m.scale);
        let x0 = r.l as f32 + r.w() as f32 * self.rng.range(0.3, 0.7);
        self.balls.push(Ball { x0, y0: r.b as f32 + 40.0 * s, x1: x, y1: y, t: 0.0, s });
    }

    #[allow(clippy::too_many_arguments)]
    fn part(&mut self, k: Pk, x: f32, y: f32, vx: f32, vy: f32, r: (f32, f32), life: (f32, f32), c: u32) {
        if self.parts.len() > 1600 {
            return;
        }
        let (r, life, rot) = (self.rng.range(r.0, r.1), self.rng.range(life.0, life.1), self.rng.f() * TAU);
        self.parts.push(Part { k, x, y, vx, vy, r, age: 0.0, life, c, rot });
    }

    /// Met à jour la liste des fenêtres, de la plus proche à la plus lointaine.
    pub fn set_windows(&mut self, wins: &[Win], dt: f32) {
        self.wins.clear();
        self.wins.extend_from_slice(wins);
        // Écrans sans barre des tâches en bas : la neige se pose au sol.
        for (i, v) in self.views.iter().enumerate() {
            let r = v.m.rect;
            let has = wins.iter().any(|w| w.taskbar && w.rect.b >= r.b - 2 && w.rect.t > r.b - r.h() / 4 && w.rect.t < r.b - 8 && w.rect.w() > r.w() / 2 && w.rect.l < r.r && w.rect.r > r.l);
            if !has {
                self.wins.insert(0, Win { id: -1 - i as isize, rect: Rect::new(r.l, r.b, r.r, r.b + 40), snow: true, taskbar: true, active: false });
            }
        }
        for p in &mut self.piles {
            p.seen = false;
        }
        if self.p.pile {
            for i in 0..self.wins.len() {
                let w = self.wins[i];
                if w.snow {
                    self.sync_pile(&w, dt);
                }
            }
        }
        // Fenêtres fermées ou réduites : leur neige tombe.
        let mut i = 0;
        while i < self.piles.len() {
            if self.piles[i].seen {
                i += 1;
            } else {
                let p = self.piles.swap_remove(i);
                self.collapse(p);
            }
        }
        self.visibility();
    }

    fn sync_pile(&mut self, w: &Win, dt: f32) {
        let scale = self
            .views
            .iter()
            .filter(|v| !v.m.rect.intersect(&Rect { b: w.rect.t + 1, t: w.rect.t - 1, ..w.rect }).is_empty())
            .map(|v| v.m.scale)
            .next()
            .unwrap_or(1.0);
        let cw = COL * scale;
        let n = ((w.rect.w() as f32 / cw).ceil() as usize).clamp(1, 6000);
        let max = scale * if w.taskbar { 6.0 + 18.0 * self.p.pile_height } else { 8.0 + 40.0 * self.p.pile_height };
        let idx = self.piles.iter().position(|p| p.id == w.id);
        let Some(idx) = idx else {
            self.piles.push(Pile {
                id: w.id,
                rect: w.rect,
                cw,
                max,
                h: vec![0.0; n],
                vis: vec![false; n],
                vis_b: vec![false; n],
                seed: self.rng.u32() % 10_000,
                ground: w.taskbar,
                active: w.active,
                vx: 0.0,
                vy: 0.0,
                seen: true,
                ice: 0.0,
            });
            return;
        };
        let p = &mut self.piles[idx];
        p.seen = true;
        p.active = w.active;
        p.max = max;
        if p.rect == w.rect && p.cw == cw {
            p.vx *= 0.8;
            p.vy *= 0.8;
            return;
        }
        let (dl, dr) = (w.rect.l - p.rect.l, w.rect.r - p.rect.r);
        let dy = w.rect.t - p.rect.t;
        let moved = dl == dr;
        if p.h.len() != n || p.cw != cw || !moved {
            // Redimensionnement : la neige reste à sa place à l'écran.
            let old = std::mem::take(&mut p.h);
            let shift = dl as f32;
            let ratio = cw / p.cw;
            p.h = (0..n)
                .map(|i| {
                    let j = ((i as f32 * ratio) + shift / p.cw).round();
                    if j < 0.0 { 0.0 } else { old.get(j as usize).copied().unwrap_or(0.0) }
                })
                .collect();
            p.vis = vec![false; n];
            p.vis_b = vec![false; n];
            p.cw = cw;
        }
        p.rect = w.rect;
        let dt = dt.max(0.004);
        let (vx, vy) = (if moved { dl as f32 / dt } else { 0.0 }, dy as f32 / dt);
        // C'est surtout l'accélération qui fait tomber la neige.
        let acc = ((vx - p.vx).powi(2) + (vy - p.vy).powi(2)).sqrt() / scale;
        let speed = (vx * vx + vy * vy).sqrt() / scale;
        p.vx = p.vx * 0.5 + vx * 0.5;
        p.vy = p.vy * 0.5 + vy * 0.5;
        let shed = (((acc - 500.0) / 5000.0).clamp(0.0, 0.5) + ((speed - 900.0) / 9000.0).clamp(0.0, 0.3)).min(0.6);
        if shed > 0.0 {
            let mut puffs = Vec::new();
            for i in 0..p.h.len() {
                if p.h[i] > 1.0 {
                    let k = shed * self.rng.range(0.2, 1.6);
                    let lost = (p.h[i] * k).min(p.h[i]);
                    p.h[i] -= lost;
                    if p.vis[i] && self.rng.chance(lost * 0.07 / scale) {
                        puffs.push((p.rect.l as f32 + i as f32 * p.cw, p.rect.t as f32 - p.h[i]));
                    }
                }
            }
            p.ice *= 1.0 - shed * 0.5;
            for (x, y) in puffs {
                let (jx, jy) = (self.rng.range(-60.0, 60.0), self.rng.range(-70.0, 10.0));
                let k = if self.rng.chance(0.4) { Pk::Clump } else { Pk::Powder };
                self.part(k, x, y, vx * 0.12 + jx, jy, (1.2 * scale, 3.8 * scale), (0.7, 1.8), 0xffffff);
            }
        }
    }

    fn collapse(&mut self, p: Pile) {
        let step = (p.h.len() / 90).max(1);
        for i in (0..p.h.len()).step_by(step) {
            if p.vis[i] && p.h[i] > 1.2 {
                let x = p.rect.l as f32 + i as f32 * p.cw;
                let y = p.rect.t as f32 - p.h[i] * 0.5;
                let (vx, vy) = (self.rng.range(-26.0, 26.0), self.rng.range(-20.0, 30.0));
                let r = (p.h[i] * 0.30).clamp(1.6, 7.0);
                self.part(Pk::Clump, x, y, vx, vy, (r * 0.7, r * 1.2), (3.0, 5.0), 0xffffff);
                if self.rng.chance(0.5) {
                    self.part(Pk::Powder, x, y, vx * 2.0, -30.0, (1.0, 2.6), (0.6, 1.4), 0xffffff);
                }
            }
        }
    }

    fn visibility(&mut self) {
        for p in &mut self.piles {
            let k = self.wins.iter().position(|w| w.id == p.id).unwrap_or(0);
            let top = p.rect.t - 1;
            let bot = p.rect.b;
            p.vis.fill(true);
            p.vis_b.fill(!p.ground);
            for w in &self.wins[..k] {
                let a = ((w.rect.l - p.rect.l) as f32 / p.cw).floor().max(0.0) as usize;
                let b = ((w.rect.r - p.rect.l) as f32 / p.cw).ceil().max(0.0) as usize;
                let (a, b) = (a.min(p.vis.len()), b.min(p.vis.len()));
                if a >= b {
                    continue;
                }
                if w.rect.t <= top && w.rect.b > top {
                    p.vis[a..b].fill(false);
                }
                if w.rect.t <= bot + 6 && w.rect.b > bot {
                    p.vis_b[a..b].fill(false);
                }
            }
        }
    }

    /// Hauteur du sol visible (barre des tâches ou bas d'écran) d'un moniteur.
    fn ground_y(&self, mon: usize) -> f32 {
        let r = self.views[mon].m.rect;
        self.piles
            .iter()
            .filter(|p| p.ground && p.rect.l < r.r && p.rect.r > r.l && p.rect.t > r.t && p.rect.t <= r.b)
            .map(|p| p.rect.t as f32)
            .next()
            .unwrap_or_else(|| {
                self.wins
                    .iter()
                    .filter(|w| w.taskbar && w.rect.l < r.r && w.rect.r > r.l && w.rect.t > r.t + r.h() / 2)
                    .map(|w| w.rect.t as f32)
                    .next()
                    .unwrap_or(r.b as f32)
            })
    }

    pub fn update(&mut self, dt: f32, cursor: (i32, i32)) {
        let dt = dt.clamp(0.001, 0.05);
        self.t += dt;
        let c = (cursor.0 as f32, cursor.1 as f32);
        let jump = (c.0 - self.cur.0).abs() + (c.1 - self.cur.1).abs() > 4000.0;
        let v = if jump { (0.0, 0.0) } else { ((c.0 - self.cur.0) / dt, (c.1 - self.cur.1) / dt) };
        self.cur_v = (self.cur_v.0 * 0.6 + v.0 * 0.4, self.cur_v.1 * 0.6 + v.1 * 0.4);
        let prev = if jump { c } else { self.cur };
        self.cur = c;

        self.update_flakes(dt);
        self.update_piles(dt, prev);
        self.update_trail(prev);
        self.update_sleigh(dt);
        self.update_train(dt);
        self.update_balls(dt);
        self.update_fireworks(dt);
        self.update_parts(dt);

        for v in &mut self.views {
            let near = self.cur.1 - (v.m.rect.t as f32) < 70.0 * v.m.scale && v.m.rect.contains(self.cur.0 as i32, self.cur.1 as i32);
            let goal = if near { 0.22 } else { 1.0 };
            v.garland += (goal - v.garland) * (dt * 7.0).min(1.0);
        }
    }

    fn spawn_flake(rng: &mut Rng, m: &Monitor, anywhere: bool) -> Flake {
        let r = m.rect;
        let depth = rng.f().powf(1.35);
        let crystal = depth > 0.55 && rng.chance(0.34);
        let s = m.scale;
        Flake {
            x: rng.range(r.l as f32, r.r as f32),
            y: if anywhere { rng.range(r.t as f32 - 20.0, r.b as f32) } else { r.t as f32 - rng.range(8.0, 60.0) },
            r: if crystal { (4.6 + depth * 5.4) * s } else { (0.9 + depth * 2.7) * s },
            vy: (30.0 + depth * 62.0) * s * rng.range(0.85, 1.15),
            depth,
            phase: rng.f() * TAU,
            freq: rng.range(0.35, 1.1),
            amp: rng.range(6.0, 24.0) * s,
            shape: if crystal { rng.below(5) as i8 } else { -1 },
            rot: rng.f() * TAU,
            vrot: rng.range(-1.1, 1.1),
            lands: rng.chance(0.62),
            push: 0.0,
        }
    }

    fn update_flakes(&mut self, dt: f32) {
        let gust = noise1(self.t * 0.11, 5) * 1.3 + noise1(self.t * 0.43, 6) * 0.5 - 0.35;
        let dirn = ((noise1(self.t * 0.012, 8) - 0.5) * 9.0).clamp(-1.0, 1.0);
        let wind = self.p.wind * 230.0 * gust * dirn;
        let (cx, cy) = self.cur;
        let cv = (self.cur_v.0.clamp(-2200.0, 2200.0), self.cur_v.1.clamp(-2200.0, 2200.0));
        let moving = cv.0.abs() + cv.1.abs() > 60.0;
        let mut hits: Vec<(usize, usize, f32)> = Vec::new();
        for v in &mut self.views {
            let m = v.m;
            let r = m.rect;
            let area = r.w() as f32 * r.h() as f32 / (m.scale * m.scale) / 2_073_600.0;
            let goal = if self.p.snow && !m.hidden { ((30.0 + 870.0 * self.p.amount.powf(1.5)) * area) as usize } else { 0 };
            // L'averse commence par le haut de l'écran.
            if v.flakes.len() < goal {
                let k = ((goal as f32 * dt / 9.0) + self.rng.f()) as usize;
                for _ in 0..k.min(goal - v.flakes.len()) {
                    v.flakes.push(Self::spawn_flake(&mut self.rng, &m, false));
                }
            }
            let mut i = 0;
            while i < v.flakes.len() {
                let f = &mut v.flakes[i];
                let sway = (self.t * f.freq * TAU * 0.5 + f.phase).sin() * f.amp;
                f.push *= 1.0 - (2.2 * dt).min(1.0);
                let mut vy = f.vy;
                if moving {
                    let (dx, dy) = (f.x - cx, f.y - cy);
                    let d2 = dx * dx + dy * dy;
                    let rad = 95.0 * m.scale;
                    if d2 < rad * rad {
                        let k = 1.0 - d2.sqrt() / rad;
                        f.push += (cv.0 * 1.1 + dx.signum() * 50.0) * k * dt * 5.0;
                        vy += cv.1 * k * 0.35;
                    }
                }
                let oy = f.y;
                f.x += (wind * (0.35 + 0.65 * f.depth) * m.scale + sway + f.push) * dt;
                f.y += vy * dt;
                f.rot += f.vrot * dt;
                let w = r.w() as f32;
                if f.x < r.l as f32 - 12.0 {
                    f.x += w + 24.0;
                } else if f.x > r.r as f32 + 12.0 {
                    f.x -= w + 24.0;
                }
                let mut dead = f.y - f.r > r.b as f32;
                if !dead {
                    for (pi, p) in self.piles.iter().enumerate() {
                        if !f.lands && !p.ground {
                            continue;
                        }
                        let col = ((f.x - p.rect.l as f32) / p.cw) as isize;
                        if f.x < p.rect.l as f32 || col as usize >= p.h.len() || !p.vis[col as usize] {
                            continue;
                        }
                        let sy = p.rect.t as f32 - p.h[col as usize];
                        if oy - 2.0 <= sy && f.y + f.r * 0.4 >= sy {
                            hits.push((pi, col as usize, f.r));
                            dead = true;
                            break;
                        }
                    }
                }
                if dead {
                    if v.flakes.len() > goal {
                        v.flakes.swap_remove(i);
                        continue;
                    }
                    v.flakes[i] = Self::spawn_flake(&mut self.rng, &m, false);
                }
                i += 1;
            }
        }
        for (pi, col, r) in hits {
            let s = self.piles[pi].cw / COL;
            self.deposit(pi, col, (r / s).min(4.5) * 9.0 * s * s);
        }
    }

    /// Ajoute `area` px² de neige autour d'une colonne.
    fn deposit(&mut self, pi: usize, col: usize, area: f32) {
        let p = &mut self.piles[pi];
        let n = p.h.len() as isize;
        const K: [f32; 9] = [0.03, 0.07, 0.12, 0.17, 0.22, 0.17, 0.12, 0.07, 0.03];
        for (j, k) in K.iter().enumerate() {
            let i = col as isize + j as isize - 4;
            if i >= 0 && i < n {
                let cap = p.cap(i as usize);
                let h = &mut p.h[i as usize];
                if *h < cap {
                    // Une couche mince grossit vite, puis de moins en moins.
                    let boost = 1.0 + 3.0 * (1.0 - *h / cap).powi(2);
                    *h = (*h + area * k * boost / p.cw).min(cap);
                }
            }
        }
    }

    fn update_piles(&mut self, dt: f32, prev: (f32, f32)) {
        let melt = if self.p.snow && self.p.pile { 0.012 } else { 2.2 };
        self.relax += dt;
        let relax = self.relax > 0.05;
        if relax {
            self.relax = 0.0;
        }
        let (cx, cy) = self.cur;
        let swept = (cx - prev.0).abs() + (cy - prev.1).abs() > 1.0;
        let mut puffs = Vec::new();
        for p in &mut self.piles {
            let s = p.cw / COL;
            for h in p.h.iter_mut() {
                *h = (*h - melt * s * dt).max(0.0);
            }
            let avg = p.h.iter().sum::<f32>() / p.h.len() as f32 / p.max;
            let goal = if self.p.icicles && self.p.pile { (avg * 1.7).min(1.0) } else { 0.0 };
            p.ice += (goal - p.ice) * (dt * if goal > p.ice { 0.03 } else { 0.8 });
            if relax {
                // Talus : la neige s'éboule quand la pente est trop forte.
                let slope = p.cw * 0.62;
                for i in 1..p.h.len() {
                    let d = p.h[i] - p.h[i - 1];
                    if d.abs() > slope {
                        let m = (d.abs() - slope) * 0.32 * d.signum();
                        p.h[i] -= m;
                        p.h[i - 1] += m;
                    } else {
                        let m = d * 0.012;
                        p.h[i] -= m;
                        p.h[i - 1] += m;
                    }
                }
                for i in 0..p.h.len() {
                    let c = p.cap(i);
                    if p.h[i] > c {
                        p.h[i] += (c - p.h[i]) * 0.2;
                    }
                }
            }
            // La souris balaie la neige.
            if swept {
                let (a, b) = (prev.0.min(cx) - 7.0 * s, prev.0.max(cx) + 7.0 * s);
                let ty = p.rect.t as f32;
                if b > p.rect.l as f32 && a < p.rect.r as f32 && cy.max(prev.1) > ty - p.max - 4.0 && cy.min(prev.1) < ty + 3.0 * s {
                    let i0 = ((a - p.rect.l as f32) / p.cw).max(0.0) as usize;
                    let i1 = (((b - p.rect.l as f32) / p.cw).max(0.0) as usize).min(p.h.len());
                    for i in i0..i1 {
                        let x = p.rect.l as f32 + i as f32 * p.cw;
                        let u = if (cx - prev.0).abs() < 1.0 { 1.0 } else { ((x - prev.0) / (cx - prev.0)).clamp(0.0, 1.0) };
                        let my = prev.1 + (cy - prev.1) * u;
                        let keep = (ty - my - 3.0 * s).max(0.0);
                        if p.vis[i] && my > ty - p.h[i] - 6.0 * s && my < ty + 3.0 * s && p.h[i] > keep {
                            let lost = (p.h[i] - keep) * 0.7;
                            p.h[i] -= lost;
                            if self.rng.chance(lost * 0.12 / s) {
                                puffs.push((x, ty - p.h[i] - lost * 0.5, s));
                            }
                        }
                    }
                }
            }
        }
        for (x, y, s) in puffs {
            let (jx, jy) = (self.rng.range(-50.0, 50.0), self.rng.range(-120.0, -20.0));
            self.part(Pk::Powder, x, y, self.cur_v.0 * 0.18 + jx, jy, (1.0 * s, 3.4 * s), (0.5, 1.3), 0xffffff);
        }
    }

    fn update_trail(&mut self, prev: (f32, f32)) {
        if !self.p.trail {
            return;
        }
        let d = ((self.cur.0 - prev.0).powi(2) + (self.cur.1 - prev.1).powi(2)).sqrt();
        if d > 600.0 {
            return;
        }
        let s = self.views.iter().find(|v| v.m.rect.contains(self.cur.0 as i32, self.cur.1 as i32)).map_or(1.0, |v| v.m.scale);
        self.trail_acc += d / s;
        while self.trail_acc > 15.0 {
            self.trail_acc -= 15.0;
            let u = self.rng.f();
            let (x, y) = (prev.0 + (self.cur.0 - prev.0) * u, prev.1 + (self.cur.1 - prev.1) * u);
            let c = [0xffe08a, 0xffffff, 0xff9a9a, 0xa8f0c0, 0xbfe4ff][self.rng.below(5)];
            let (vx, vy) = (self.rng.range(-20.0, 20.0), self.rng.range(8.0, 50.0));
            self.part(Pk::Star, x + 6.0 * s, y + 10.0 * s, vx, vy, (2.2 * s, 5.0 * s), (0.5, 1.1), c);
        }
    }

    fn update_sleigh(&mut self, dt: f32) {
        if self.sleigh.is_none() {
            if self.p.santa {
                self.next_sleigh -= dt;
            }
            if self.want_sleigh || (self.p.santa && self.next_sleigh <= 0.0) {
                self.want_sleigh = false;
                let vis: Vec<usize> = (0..self.views.len()).filter(|&i| !self.views[i].m.hidden).collect();
                if vis.is_empty() {
                    self.next_sleigh = 5.0;
                    return;
                }
                let mon = vis[self.rng.below(vis.len())];
                let m = self.views[mon].m;
                let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let half = art::SLEIGH_W * 0.41 * m.scale;
                let x = if dir > 0.0 { m.rect.l as f32 - half } else { m.rect.r as f32 + half };
                let y0 = m.rect.t as f32 + m.rect.h() as f32 * self.rng.range(0.13, 0.30);
                let g = self.rng.range(0.25, 0.75);
                self.sleigh = Some(Sleigh { mon, x, y0, dir, t: 0.0, gifts: vec![g] });
                self.events.push(Event::SleighStart);
            }
            return;
        }
        let Some(mut s) = self.sleigh.take() else { return };
        let m = self.views[s.mon].m;
        s.t += dt;
        s.x += s.dir * 215.0 * m.scale * dt;
        let y = s.y(m.scale);
        let half = art::SLEIGH_W * 0.41 * m.scale;
        // Poussière d'étoiles derrière les patins
        for _ in 0..2 {
            let x = s.x - s.dir * self.rng.range(half * 0.35, half * 1.02);
            let yy = y + self.rng.range(0.26, 0.5) * art::SLEIGH_H * 0.82 * m.scale;
            let (vx, vy) = (-s.dir * self.rng.range(0.0, 60.0), self.rng.range(4.0, 42.0));
            let c = if self.rng.chance(0.7) { 0xffe08a } else { 0xffffff };
            self.part(Pk::Star, x, yy, vx, vy, (1.6 * m.scale, 4.8 * m.scale), (0.7, 1.9), c);
        }
        let u = (s.x - m.rect.l as f32) / m.rect.w() as f32;
        let u = if s.dir > 0.0 { u } else { 1.0 - u };
        if s.gifts.first().is_some_and(|&g| u > g) {
            s.gifts.remove(0);
            self.events.push(Event::DropGift((s.x - s.dir * half * 0.6) as i32, (y + 30.0 * m.scale) as i32));
        }
        let out = if s.dir > 0.0 { s.x - half * 1.1 > m.rect.r as f32 } else { s.x + half * 1.1 < m.rect.l as f32 };
        if out {
            self.next_sleigh = self.rng.range(150.0, 300.0);
        } else {
            self.sleigh = Some(s);
        }
    }

    fn update_train(&mut self, dt: f32) {
        if self.train.is_none() {
            if self.p.train {
                self.next_train -= dt;
            }
            if self.want_train || (self.p.train && self.next_train <= 0.0) {
                self.want_train = false;
                let vis: Vec<usize> = (0..self.views.len()).filter(|&i| !self.views[i].m.hidden).collect();
                if vis.is_empty() {
                    self.next_train = 5.0;
                    return;
                }
                let mon = vis[self.rng.below(vis.len())];
                let m = self.views[mon].m;
                let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let half = art::TRAIN_W * 0.43 * m.scale;
                let x = if dir > 0.0 { m.rect.l as f32 - half } else { m.rect.r as f32 + half };
                self.train = Some(Train { mon, x, dir, t: 0.0 });
                self.events.push(Event::TrainStart);
            }
            return;
        }
        let Some(mut t) = self.train.take() else { return };
        let m = self.views[t.mon].m;
        let k = 0.86 * m.scale;
        let old = t.t;
        t.t += dt;
        t.x += t.dir * 88.0 * m.scale * dt;
        let half = art::TRAIN_W * 0.5 * k;
        let gy = self.ground_y(t.mon);
        // Fumée
        if (t.t * 5.0) as i32 != (old * 5.0) as i32 {
            let x = t.x + t.dir * (369.0 - art::TRAIN_W * 0.5) * k;
            let y = gy - 78.0 * k;
            let (vx, vy) = (-t.dir * self.rng.range(8.0, 22.0), self.rng.range(-46.0, -30.0));
            self.part(Pk::Smoke, x, y, vx, vy, (5.0 * m.scale, 8.0 * m.scale), (1.4, 2.2), 0xffffff);
        }
        // Chasse-neige
        let front = t.x + t.dir * half;
        let mut puffs = Vec::new();
        for p in self.piles.iter_mut().filter(|p| p.ground && (p.rect.t as f32 - gy).abs() < 2.0) {
            let i = ((front - p.rect.l as f32) / p.cw) as isize;
            for j in -5..=5 {
                let c = i + j;
                if c >= 0 && (c as usize) < p.h.len() {
                    let h = &mut p.h[c as usize];
                    let floor = 2.0 * m.scale;
                    if *h > floor {
                        let l = (*h - floor) * 0.3;
                        *h -= l;
                        if self.rng.chance(l * 0.20 / m.scale) {
                            puffs.push(p.rect.t as f32 - *h);
                        }
                    }
                }
            }
        }
        for y in puffs {
            let (vx, vy) = (t.dir * self.rng.range(30.0, 130.0), self.rng.range(-130.0, -40.0));
            self.part(Pk::Powder, front, y, vx, vy, (1.0 * m.scale, 3.2 * m.scale), (0.5, 1.1), 0xffffff);
        }
        let out = if t.dir > 0.0 { t.x - half * 1.05 > m.rect.r as f32 } else { t.x + half * 1.05 < m.rect.l as f32 };
        if out {
            self.next_train = self.rng.range(110.0, 240.0);
        } else {
            self.train = Some(t);
        }
    }

    fn update_balls(&mut self, dt: f32) {
        let mut landed = Vec::new();
        self.balls.retain_mut(|b| {
            b.t += dt / 0.42;
            if b.t >= 1.0 {
                landed.push((b.x1, b.y1, b.s));
            }
            b.t < 1.0
        });
        for (x, y, s) in landed {
            self.events.push(Event::Splat);
            let kind = self.rng.below(4);
            let k = self.rng.range(0.8, 1.15);
            self.splats.push(Splat { x, y, age: 0.0, kind, s: k });
            if self.splats.len() > 60 {
                self.splats.remove(0);
            }
            for _ in 0..26 {
                let a = self.rng.f() * TAU;
                let v = self.rng.range(60.0, 330.0) * s;
                let k = if self.rng.chance(0.3) { Pk::Clump } else { Pk::Powder };
                self.part(k, x, y, a.cos() * v, a.sin() * v - 60.0, (1.2 * s, 4.2 * s), (0.5, 1.4), 0xffffff);
            }
            // L'impact décroche la neige alentour.
            for p in &mut self.piles {
                if (p.rect.t as f32 - y).abs() < 60.0 * s {
                    for i in 0..p.h.len() {
                        let d = (p.rect.l as f32 + i as f32 * p.cw - x).abs() / (90.0 * s);
                        if d < 1.0 && p.vis[i] {
                            p.h[i] *= d;
                        }
                    }
                }
            }
        }
        self.splats.retain_mut(|s| {
            s.age += dt;
            s.y += (3.0 + s.age * 3.0) * dt;
            s.age < 9.0
        });
    }

    fn update_fireworks(&mut self, dt: f32) {
        if self.fireworks <= 0.0 {
            return;
        }
        self.fireworks -= dt;
        self.next_rocket -= dt;
        if self.next_rocket <= 0.0 && !self.views.is_empty() {
            self.next_rocket = self.rng.range(0.25, 0.8);
            let m = self.views[self.rng.below(self.views.len())].m;
            let x = self.rng.range(m.rect.l as f32 + 80.0, m.rect.r as f32 - 80.0);
            let h = m.rect.h() as f32 * self.rng.range(0.5, 0.85);
            let life = self.rng.range(0.9, 1.25);
            let c = [0xff5a5a, 0xffd34d, 0x5ad1ff, 0x7dff8e, 0xff8be0, 0xffffff][self.rng.below(6)];
            let vx = self.rng.range(-30.0, 30.0);
            self.part(Pk::Rocket(c), x, m.rect.b as f32, vx, -h / life * 1.35, (2.2 * m.scale, 2.6 * m.scale), (life, life), 0xffe9b0);
        }
    }

    fn update_parts(&mut self, dt: f32) {
        let mut parts = std::mem::take(&mut self.parts);
        let mut bursts = Vec::new();
        let mut trails = Vec::new();
        let mut hits = Vec::new();
        parts.retain_mut(|p| {
            p.age += dt;
            let (g, drag) = match p.k {
                Pk::Powder => (150.0, 2.2),
                Pk::Clump => (720.0, 0.2),
                Pk::Spark => (90.0, 1.7),
                Pk::Star => (30.0, 1.4),
                Pk::Smoke => (-12.0, 0.5),
                Pk::Confetti => (300.0, 1.9),
                Pk::Rocket(_) => (0.0, 0.75),
            };
            p.vy += g * dt;
            let k = 1.0 - (drag * dt).min(0.9);
            p.vx *= k;
            p.vy *= k;
            let oy = p.y;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.rot += dt * 7.0;
            if let Pk::Rocket(c) = p.k {
                trails.push((p.x, p.y));
                if p.age >= p.life {
                    bursts.push((p.x, p.y, c, p.r));
                }
            }
            if p.k == Pk::Clump && p.vy > 0.0 {
                for (pi, q) in self.piles.iter().enumerate() {
                    let col = (p.x - q.rect.l as f32) / q.cw;
                    if col >= 0.0 && (col as usize) < q.h.len() && q.vis[col as usize] {
                        let sy = q.rect.t as f32 - q.h[col as usize];
                        if oy < sy && p.y >= sy {
                            hits.push((pi, col as usize, p.r, p.x, sy));
                            return false;
                        }
                    }
                }
            }
            p.age < p.life
        });
        self.parts = parts;
        for (pi, col, r, x, y) in hits {
            self.deposit(pi, col, r * r * 3.0);
            if self.rng.chance(0.5) {
                self.part(Pk::Powder, x, y, 0.0, -40.0, (0.8, 2.2), (0.3, 0.8), 0xffffff);
            }
        }
        for (x, y) in trails {
            let vx = self.rng.range(-12.0, 12.0);
            self.part(Pk::Spark, x, y, vx, 30.0, (0.8, 1.7), (0.2, 0.5), 0xffd08a);
        }
        for (x, y, c, s) in bursts {
            self.events.push(Event::Boom);
            let s = s / 2.4;
            let n = 74;
            let two = self.rng.chance(0.4);
            let ring = self.rng.chance(0.25);
            for i in 0..n {
                let a = i as f32 / n as f32 * TAU;
                let v = if ring { 330.0 } else { 390.0 * self.rng.f().sqrt() } * s;
                let col = if two && i % 2 == 0 { 0xffffff } else { c };
                self.part(Pk::Spark, x, y, a.cos() * v, a.sin() * v, (1.5 * s, 2.9 * s), (0.9, 1.9), col);
            }
        }
    }

    // ---------------------------------------------------------------- rendu

    /// Dessine le moniteur `i`. Renvoie la zone à envoyer à l'écran.
    pub fn draw(&mut self, i: usize, s: &mut Surface) -> Rect {
        let old = s.clear_dirty();
        let Some(v) = self.views.get(i) else { return old };
        if v.m.hidden {
            return old;
        }
        let (ox, oy) = (v.m.rect.l as f32, v.m.rect.t as f32);
        let a = &self.assets[self.asset(v.m.scale)];
        let sc = v.m.scale;

        if self.p.garland {
            self.draw_garland(s, v, a);
        }
        if self.p.window_lights {
            for p in self.piles.iter().filter(|p| p.active && !p.ground) {
                self.draw_window_lights(s, p, a, ox, oy, sc);
            }
        }
        if let Some(t) = self.train.as_ref().filter(|t| t.mon == i) {
            let sp = &a.train[(t.dir < 0.0) as usize][(t.t * 14.0) as usize % art::TRAIN_FRAMES];
            let y = self.ground_y(i) - sp.h as f32 * 0.5 + 1.5 * sc;
            s.blit_rot(sp, t.x - ox, y - oy, 0.0, 1.0, 1.0);
        }
        for p in &self.piles {
            self.draw_pile(s, p, ox, oy, sc);
        }
        for f in &v.flakes {
            let (x, y) = (f.x - ox, f.y - oy);
            let al = 0.45 + 0.5 * f.depth;
            if f.shape < 0 {
                if f.depth > 0.35 {
                    s.disc(x + 0.4, y + 0.8, f.r + 0.7, 0x5f86b0, 0.26 * al, 1.4 + f.r * 0.5);
                }
                s.disc(x, y, f.r, 0xffffff, al, 1.0 + f.r * 0.55);
            } else {
                let sp = &a.crystals[f.shape as usize];
                s.blit_rot(sp, x, y, f.rot, f.r * 2.0 / sp.w as f32, al);
            }
        }
        if let Some(l) = self.sleigh.as_ref().filter(|l| l.mon == i) {
            let sp = &a.sleigh[(l.dir < 0.0) as usize][(l.t * 15.0) as usize % art::SLEIGH_FRAMES];
            let tilt = (l.y(sc) - l.y_at(l.t - 0.1, sc)) / (21.5 * sc) * l.dir;
            s.blit_rot(sp, l.x - ox, l.y(sc) - oy, tilt.clamp(-0.3, 0.3), 1.0, 1.0);
        }
        for p in &self.splats {
            let al = (1.0 - (p.age - 6.0) / 3.0).clamp(0.0, 1.0);
            let pop = 0.7 + 0.3 * (p.age * 14.0).min(1.0);
            let sp = &a.splats[p.kind];
            s.blit_rot(sp, p.x - ox, p.y - oy, p.kind as f32, p.s * pop, al);
        }
        for p in &self.parts {
            self.draw_part(s, p, p.x - ox, p.y - oy);
        }
        for b in &self.balls {
            let u = b.t;
            let x = b.x0 + (b.x1 - b.x0) * u;
            let y = b.y0 + (b.y1 - b.y0) * u - (u * PI).sin() * 130.0 * b.s;
            s.blit_rot(&a.ball, x - ox, y - oy, u * 7.0, 1.5 - u * 0.95, 1.0);
        }
        s.dirty.iter().fold(old, |r, d| r.union(d))
    }

    fn draw_part(&self, s: &mut Surface, p: &Part, x: f32, y: f32) {
        let u = p.age / p.life;
        match p.k {
            Pk::Powder => s.disc(x, y, p.r, p.c, 0.9 * (1.0 - u), 1.6),
            Pk::Clump => s.disc(x, y, p.r, 0xf4f9ff, (4.0 * (1.0 - u)).min(1.0), 1.4),
            Pk::Smoke => s.glow(x, y, p.r * (1.6 + u * 3.4), p.c, 0.75 * (1.0 - u)),
            Pk::Spark | Pk::Rocket(_) => {
                let a = (1.0 - u).powf(0.7);
                s.glow(x, y, p.r * 4.0, p.c, 0.45 * a);
                s.disc(x, y, p.r * (0.6 + 0.4 * a), p.c, a, 1.2);
            }
            Pk::Star => {
                let a = (1.0 - u) * (0.65 + 0.35 * (p.age * 17.0 + p.rot).sin());
                s.glow(x, y, p.r * 2.0, p.c, 0.5 * a);
                let l = p.r * (1.0 - u * 0.5);
                let (xi, yi) = (x as i32, y as i32);
                let n = l.ceil() as i32;
                let c = s.touch(xi - n, yi - n, xi + n + 1, yi + n + 1);
                for d in -n..=n {
                    let k = ((1.0 - d.abs() as f32 / (l + 0.5)).max(0.0) * a * 255.0) as u32;
                    let px = scale_px(opaque(p.c), k);
                    if c.contains(xi + d, yi) {
                        s.put(xi + d, yi, px);
                    }
                    if d != 0 && c.contains(xi, yi + d) {
                        s.put(xi, yi + d, px);
                    }
                }
            }
            Pk::Confetti => {
                let w = (p.r * (p.rot * 1.3).cos().abs()).max(0.6);
                s.fill_rect((x - w) as i32, (y - p.r * 0.6) as i32, (x + w).ceil() as i32, (y + p.r * 0.6).ceil() as i32, p.c, (3.0 * (1.0 - u)).min(1.0));
            }
        }
    }

    fn draw_pile(&self, s: &mut Surface, p: &Pile, ox: f32, oy: f32, sc: f32) {
        let l = p.rect.l - ox as i32;
        let top = p.rect.t as f32 - oy;
        let x0 = l.max(0);
        let x1 = (p.rect.r - ox as i32).min(s.w);
        if x0 >= x1 || top < -2.0 || top > s.h as f32 + 2.0 {
            return;
        }
        let hmax = p.h.iter().cloned().fold(0.0, f32::max);
        if hmax > 0.5 {
            let c = s.touch(x0, (top - hmax - 2.0) as i32, x1, (top + 9.0 * sc) as i32);
            for x in c.l..c.r {
                let f = ((x - l) as f32 + 0.5) / p.cw - 0.5;
                let i = f.floor().max(0.0) as usize;
                if !p.vis[i.min(p.vis.len() - 1)] {
                    continue;
                }
                let j = (i + 1).min(p.h.len() - 1);
                let u = (f - i as f32).clamp(0.0, 1.0);
                let h = p.h[i] + (p.h[j] - p.h[i]) * u;
                if h < 0.35 {
                    continue;
                }
                let wx = (x - l) as f32 / sc;
                // Relief de surface et petites coulures sur le bord.
                let bump = (noise1(wx * 0.055, p.seed) - 0.5) * h * 0.30 + (noise1(wx * 0.21, p.seed + 1) - 0.5) * h.min(6.0) * 0.28;
                let ytop = top - (h + bump).max(0.4);
                let drip = noise1(wx * 0.075, p.seed + 2);
                let lip = if p.ground { h * 0.10 } else { (h * 0.42).min(8.0 * sc) * drip * drip };
                let ybot = (top + lip).min(c.b as f32);
                let span = (ybot - ytop).max(1.0);
                let (a, b) = (i.saturating_sub(4), (i + 5).min(p.h.len() - 1));
                let slope = (p.h[b] - p.h[a] + (p.h[(b + 1).min(p.h.len() - 1)] - p.h[(a + 1).min(b)] - p.h[b] + p.h[a]) * u) / (p.cw * 9.0);
                let light = (slope * 0.45).clamp(-0.22, 0.22);
                for y in (ytop.floor() as i32).max(c.t)..(ybot.ceil() as i32).min(c.b) {
                    let cov = ((y as f32 + 1.0 - ytop).min(1.0)).min(ybot - y as f32).clamp(0.0, 1.0);
                    let k = (((y as f32 + 0.5 - ytop) / span) * 0.9 + light - 0.10).clamp(0.0, 1.0);
                    // Du blanc pur au bleu glacé vers le bas.
                    let q = (k * k * 255.0) as u32;
                    let rgb = ((255 - q * 62 / 255) << 16) | ((255 - q * 38 / 255) << 8) | (255 - q * 12 / 255);
                    s.put(x, y, scale_px(opaque(rgb), (cov * 252.0) as u32));
                }
            }
            // Paillettes
            let n = ((x1 - x0) as f32 / (60.0 * sc)) as u32;
            for k in 0..n {
                let e = (self.t * 0.55 + hash(k + p.seed)).floor();
                let ph = (self.t * 0.55 + hash(k + p.seed)).fract();
                let u = hash(k.wrapping_mul(31) + e as u32 * 7 + p.seed);
                let ci = (u * (p.h.len() - 1) as f32) as usize;
                if p.vis[ci] && p.h[ci] > 5.0 * sc {
                    let a = (ph * PI).sin().powi(4);
                    let x = l as f32 + ci as f32 * p.cw;
                    let y = top - p.h[ci] * (0.25 + 0.6 * hash(k + e as u32 * 13));
                    s.glow(x, y, 3.2 * sc, 0xcfe9ff, a);
                    s.disc(x, y, 0.9 * sc, 0xffffff, a, 1.0);
                }
            }
        }
        if p.ice > 0.04 && !p.ground {
            self.draw_icicles(s, p, l, oy, sc);
        }
    }

    fn draw_icicles(&self, s: &mut Surface, p: &Pile, l: i32, oy: f32, sc: f32) {
        let y0 = p.rect.b - oy as i32;
        if y0 < 0 || y0 >= s.h - 4 {
            return;
        }
        let w = p.rect.w() as f32;
        let mut x = 12.0 * sc;
        let mut k = 0u32;
        while x < w - 12.0 * sc {
            let a = hash(p.seed + k * 5);
            let b = hash(p.seed + k * 5 + 1);
            let cluster = noise1(x / sc * 0.011, p.seed + 3);
            let len = (6.0 + 30.0 * a * a) * sc * p.ice * (0.25 + cluster);
            let hw = (1.5 + 2.4 * a) * sc;
            let ci = ((x / p.cw) as usize).min(p.vis_b.len() - 1);
            if p.vis_b[ci] && cluster > 0.34 && len > 3.0 {
                let cx = l as f32 + x;
                let c = s.touch((cx - hw - 1.0) as i32, y0, (cx + hw + 2.0) as i32, y0 + len as i32 + 1);
                for y in c.t..c.b {
                    let u = (y - y0) as f32 / len;
                    let r = hw * (1.0 - u).max(0.0).powf(0.75) + 0.3;
                    for px in c.l..c.r {
                        let d = px as f32 + 0.5 - cx;
                        let cov = (r - d.abs() + 0.5).clamp(0.0, 1.0);
                        if cov > 0.0 {
                            let hi = (1.0 - ((d + r * 0.35).abs() / (r * 0.5 + 0.4))).clamp(0.0, 1.0);
                            let rgb = ((190.0 + 65.0 * hi) as u32) << 16 | ((220.0 + 35.0 * hi) as u32) << 8 | 252;
                            s.put(px, y, scale_px(opaque(rgb), (cov * (175.0 + 70.0 * hi) * (1.0 - u * 0.25)) as u32));
                        }
                    }
                }
            }
            x += (7.0 + 17.0 * b) * sc;
            k += 1;
        }
    }

    fn bulb_level(&self, i: usize) -> f32 {
        // Quatre ambiances lumineuses qui s'enchaînent.
        let mode = (self.t / 11.0) as i32 % 4;
        let t = self.t;
        let v = match mode {
            0 => 0.62 + 0.38 * (t * 2.4 + i as f32 * 2.1).sin(),
            1 => if (i + (t * 2.5) as usize) % 3 == 0 { 1.0 } else { 0.28 },
            2 => 0.5 + 0.5 * (t * 3.6 - i as f32 * 0.42).sin(),
            _ => if (i + (t * 1.5) as usize) % 2 == 0 { 1.0 } else { 0.25 },
        };
        v.clamp(0.0, 1.0)
    }

    fn draw_garland(&self, s: &mut Surface, v: &View, a: &Assets) {
        let sc = v.m.scale;
        let n = ((s.w as f32 / (210.0 * sc)).round() as usize).max(2);
        let seg = s.w as f32 / n as f32;
        let al = v.garland;
        let sway = |x: f32| (self.t * 0.8 + x * 0.004).sin() * 1.1 * sc;
        let wire = |x: f32| {
            let u = (x / seg).fract();
            let k = 1.0 - (2.0 * u - 1.0).powi(2);
            1.5 * sc + k * (15.0 * sc + sway(x))
        };
        let c = s.touch(0, 0, s.w, (22.0 * sc) as i32);
        for x in c.l..c.r {
            let y = wire(x as f32);
            // Deux brins torsadés
            for (ph, col) in [(0.0f32, 0xff14_4a2e_u32), (PI, 0xff25_7a4c)] {
                let yy = y + (x as f32 * 0.32 / sc + ph).sin() * 1.3 * sc;
                let r = 1.05 * sc;
                for py in ((yy - r - 1.0) as i32).max(0)..((yy + r + 2.0) as i32).min(c.b) {
                    let cov = (r - (py as f32 + 0.5 - yy).abs() + 0.5).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        s.put(x, py, scale_px(col, (cov * al * 255.0) as u32));
                    }
                }
            }
        }
        let per = 7;
        for i in 0..n * per {
            let x = (i as f32 + 0.5) * seg / per as f32;
            let y = wire(x);
            let on = self.bulb_level(i);
            let sp = &a.bulbs[i % 5];
            let cy = y + sp.h as f32 * 0.42;
            s.blit_center(&a.glows[i % 5], x, cy + 2.0 * sc, 0.62 * on * al);
            let tilt = ((x / seg).fract() - 0.5) * -0.5 + (self.t * 1.3 + i as f32).sin() * 0.05;
            s.blit_rot(sp, x, cy, tilt, 1.0, (0.5 + 0.5 * on) * al);
        }
    }

    fn draw_window_lights(&self, s: &mut Surface, p: &Pile, a: &Assets, ox: f32, oy: f32, sc: f32) {
        let r = Rect::new(p.rect.l - ox as i32, p.rect.t - oy as i32, p.rect.r - ox as i32, p.rect.b - oy as i32);
        if r.t <= 2 && r.b >= s.h - 80 {
            return;
        }
        let step = 34.0 * sc;
        let d = 1.0 * sc;
        let mut i = 0usize;
        let mut put = |s: &mut Surface, x: f32, y: f32, ang: f32, w: &World| {
            let on = w.bulb_level(i);
            s.blit_center(&a.small_glows[i % 5], x, y, 0.6 * on);
            s.blit_rot(&a.small_bulbs[i % 5], x, y, ang, 1.0, 0.55 + 0.45 * on);
            i += 1;
        };
        let (l, t, rr, b) = (r.l as f32, r.t as f32, r.r as f32, r.b as f32);
        // Fil le long des trois côtés
        for (x0, y0, x1, y1) in [(l - d - 1.0, t, l - d + 1.0, b + d), (rr + d - 1.0, t, rr + d + 1.0, b + d), (l - d, b + d - 1.0, rr + d, b + d + 1.0)] {
            s.fill_rect(x0 as i32, y0 as i32, x1 as i32, y1 as i32, 0x1c5e3a, 0.9);
        }
        let n = (((b - t) / step) as usize).max(1);
        for k in 0..n {
            put(s, l - d - 5.0 * sc, t + (k as f32 + 0.6) * (b - t) / n as f32, PI * 0.5, self);
        }
        let m = (((rr - l) / step) as usize).max(1);
        for k in 0..m {
            put(s, l + (k as f32 + 0.5) * (rr - l) / m as f32, b + d + 6.0 * sc, 0.0, self);
        }
        for k in 0..n {
            put(s, rr + d + 5.0 * sc, b - (k as f32 + 0.6) * (b - t) / n as f32, -PI * 0.5, self);
        }
    }

    /// Avance la simulation sans attendre (tests et aperçus).
    pub fn prefill(&mut self, k: f32) {
        for v in &mut self.views {
            let m = v.m;
            let area = m.rect.w() as f32 * m.rect.h() as f32 / (m.scale * m.scale) / 2_073_600.0;
            let goal = ((30.0 + 870.0 * self.p.amount.powf(1.5)) * area) as usize;
            v.flakes = (0..goal).map(|_| Self::spawn_flake(&mut self.rng, &m, true)).collect();
        }
        for p in &mut self.piles {
            for i in 0..p.h.len() {
                p.h[i] = p.cap(i) * k;
            }
            p.ice = k;
        }
    }

    /// Neige moyenne sur une fenêtre, en pixels.
    pub fn snow_on(&self, id: isize) -> Option<f32> {
        self.piles.iter().find(|p| p.id == id).map(|p| p.h.iter().sum::<f32>() / p.h.len() as f32)
    }
    pub fn count_flakes(&self) -> usize {
        self.views.iter().map(|v| v.flakes.len()).sum()
    }
    pub fn count_parts(&self) -> usize {
        self.parts.len()
    }
}

impl Sleigh {
    fn y(&self, sc: f32) -> f32 {
        self.y_at(self.t, sc)
    }
    fn y_at(&self, t: f32, sc: f32) -> f32 {
        self.y0 + ((t * 0.9).sin() * 26.0 + (t * 2.3).sin() * 6.0) * sc
    }
}

impl Pile {
    /// Hauteur maximale d'une colonne : profil arrondi aux extrémités.
    fn cap(&self, i: usize) -> f32 {
        let x = (i as f32 + 0.5) * self.cw;
        let w = self.h.len() as f32 * self.cw;
        let s = self.cw / COL;
        let e = if self.ground { 1.0 } else { (x.min(w - x).max(0.0) / (46.0 * s)).min(1.0) };
        let round = (e * (2.0 - e)).max(0.0).powf(0.8);
        self.max * round * (0.62 + 0.38 * noise1(x / s * 0.013, self.seed + 9))
    }
}
