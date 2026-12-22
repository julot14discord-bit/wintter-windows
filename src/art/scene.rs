//! Décors animés du bureau : traîneau, petit train, ampoules, givre,
//! curseurs, icône et fond d'écran.

use super::Kind;
use crate::canvas::*;
use crate::gfx::{hash, noise1, Rng, Sprite};
use std::f32::consts::{PI, TAU};
use tiny_skia::{PathBuilder, Transform};

pub const SLEIGH_W: f32 = 446.0;
pub const SLEIGH_H: f32 = 124.0;
pub const SLEIGH_FRAMES: usize = 12;

fn side_deer(cv: &mut Canvas, x: f32, y: f32, ph: f32, lead: bool) {
    let bob = (ph * TAU).sin() * 2.6;
    cv.at(x, y + bob, |cv| {
        let leg = |cv: &mut Canvas, lx: f32, p: f32, c: u32| {
            let a = (ph + p) * TAU;
            cv.rot(a.sin() * 34.0, lx, 8.0, |cv| {
                cv.line(&format!("M{lx} 6 L{} 20", lx + 1.0), rgb(c), 5.0);
                cv.rot(18.0 + a.cos() * 26.0, lx + 1.0, 20.0, |cv| {
                    cv.line(&format!("M{} 20 L{lx} 33", lx + 1.0), rgb(c), 3.6);
                    cv.line(&format!("M{lx} 33 l2.4 2"), rgb(0x23140a), 4.2);
                });
            });
        };
        leg(cv, -20.0, 0.55, 0x5d3719);
        leg(cv, 16.0, 0.05, 0x5d3719);
        cv.path("M-28 -6 q-7 -4 -8 -9 q8 0 11 5 Z", rgb(0xf0e2cc));
        cv.path("M-27 -4 C-26 -13 -12 -12 0 -11 C10 -12 20 -14 25 -6 C28 4 22 12 12 12 C2 10 -8 13 -18 12 C-26 11 -28 4 -27 -4 Z",
            lin(0.0, -13.0, 0.0, 13.0, &[(0.0, 0xa86f3c), (1.0, 0x74451f)]));
        leg(cv, -17.0, 0.0, 0x81502a);
        leg(cv, 20.0, 0.5, 0x81502a);
        // Cou et tête
        cv.path("M14 -8 C20 -16 24 -24 26 -32 L38 -28 C36 -16 32 -4 24 4 Z", lin(14.0, 0.0, 38.0, -20.0, &[(0.0, 0x8e5a2e), (1.0, 0xa86f3c)]));
        cv.path("M24 -30 C24 -40 36 -42 42 -36 C48 -33 54 -30 53 -26 C52 -21 44 -22 38 -23 C30 -22 25 -24 24 -30 Z", rgb(0xa86f3c));
        cv.path("M27 -36 q-9 -3 -12 2 q6 5 12 2 Z", rgb(0x74451f));
        cv.circle(37.0, -32.5, 1.7, rgb(0x20130a));
        cv.line("M32 -39 C28 -46 22 -48 16 -50 M27 -45 C27 -50 28 -53 30 -57 M34 -39 C35 -47 40 -50 45 -54 M37 -48 C42 -48 46 -47 49 -45", rgb(0xd9b98c), 2.4);
        // Harnais
        cv.line("M22 -14 Q29 -8 34 -12 M6 -11 Q9 2 6 12", rgb(0xd8303c), 3.2);
        cv.circle(28.0, -9.6, 2.4, rgb(0xf5c84c));
        if lead {
            cv.glow(53.0, -27.0, 18.0, 0xff3b30, 0.95);
            cv.circle(53.0, -27.0, 4.0, rad(52.0, -28.4, 5.0, &[(0.0, 0xffb0a4), (0.5, 0xf42d2d), (1.0, 0xb5121c)]));
        } else {
            cv.circle(53.0, -27.4, 2.3, rgb(0x20130a));
        }
    });
}

/// Le traîneau du Père Noël tiré par trois rennes, tourné vers la droite.
pub fn sleigh(scale: f32, frame: usize) -> Sprite {
    let mut cv = Canvas::scaled(SLEIGH_W, SLEIGH_H, scale);
    let cv = &mut cv;
    let t = frame as f32 / SLEIGH_FRAMES as f32;
    // Rênes
    cv.line("M98 62 C150 76 190 60 226 68 M98 64 C180 88 250 62 300 66 M98 66 C220 96 320 66 378 64", rgba(0x4a2a11, 0.9), 1.8);
    for (i, x) in [218.0, 294.0, 370.0].into_iter().enumerate() {
        side_deer(cv, x, 76.0 - i as f32 * 2.0, t + i as f32 * 0.29, i == 2);
    }
    cv.rot(1.8 * (t * TAU).sin(), 70.0, 90.0, |cv| {
        // Hotte pleine de cadeaux
        cv.path("M10 70 C-4 44 8 22 28 20 C46 18 58 34 56 70 Z", lin(4.0, 20.0, 56.0, 70.0, &[(0.0, 0xc08c50), (1.0, 0x744820)]));
        for (x, y, c, r, a) in [(16.0, 6.0, 0x2a66b0, 0xffffff, -12.0), (32.0, 0.0, 0x1f8a4c, 0xf5c84c, 8.0), (26.0, 12.0, 0xc81e2d, 0xfff0c0, -4.0)] {
            cv.rot(a, x + 8.0, y + 8.0, |cv| {
                cv.rrect(x, y, 17.0, 17.0, 1.5, rgb(c));
                cv.rect(x + 6.6, y, 3.8, 17.0, rgb(r));
                cv.rect(x, y + 6.6, 17.0, 3.8, rgb(r));
            });
        }
        cv.path("M8 28 q10 -9 20 -3 q12 -7 24 5 q-12 7 -22 2 q-12 6 -22 -4 Z", rgb(0xd9ab6b));
        // Père Noël
        cv.path("M60 78 C56 50 66 40 80 40 C96 40 104 54 102 78 Z", lin(60.0, 0.0, 104.0, 0.0, &[(0.0, 0xa01824), (0.5, 0xdd3642), (1.0, 0xa01824)]));
        cv.line("M84 54 Q96 64 106 60", rgb(0xd22c39), 11.0);
        cv.circle(108.0, 60.0, 5.6, rgb(0x2f8f55));
        cv.line("M99 60 l3 3", rgb(0xf6fafe), 7.0);
        cv.path("M74 32 C70 44 78 60 92 58 C100 54 100 42 97 34 Z", rgb(0xf6fafe));
        cv.circle(86.0, 31.0, 11.0, rad(84.0, 28.0, 14.0, &[(0.0, 0xffdcc2), (1.0, 0xf0b592)]));
        cv.circle(91.0, 29.0, 1.6, rgb(0x2c2320));
        cv.circle(97.0, 33.0, 3.0, rgb(0xf09a80));
        cv.path("M84 38 q8 -4 15 0 q-3 6 -8 5 q-5 0 -7 -5 Z", rgb(0xffffff));
        let w = 3.0 * (t * TAU).sin();
        cv.path(&format!("M73 26 C70 8 84 2 98 22 L74 28 Z M76 14 C68 6 58 10 {} {} C62 16 68 18 74 26 Z", 50.0, 14.0 + w), lin(56.0, 6.0, 96.0, 26.0, &[(0.0, 0xb51b29), (1.0, 0xe8434e)]));
        cv.circle(50.0, 15.0 + w, 5.4, rgb(0xffffff));
        cv.line("M74 26 Q86 18 98 22", rgb(0xffffff), 7.0);
        // Caisse du traîneau
        cv.path("M2 48 C-6 62 0 92 26 96 L108 96 C128 96 136 82 132 64 C130 54 118 56 120 66 C122 76 112 78 100 74 C74 66 40 82 22 60 C16 52 8 42 2 48 Z",
            lin(0.0, 50.0, 0.0, 98.0, &[(0.0, 0xe8434e), (0.5, 0xc01f2d), (1.0, 0x82101c)]));
        cv.line("M4 50 C10 48 16 56 22 62 C40 84 74 68 100 76 C112 80 124 78 121 66", rgb(0xf5c84c), 3.6);
        cv.line("M30 86 q8 -10 16 0 q8 10 16 0 q8 -10 16 0 q8 10 16 0", rgba(0xf5c84c, 0.9), 2.4);
        // Patins
        cv.line("M8 112 L118 112 C140 112 148 98 138 90", rgb(0x8a5c14), 5.6);
        cv.line("M8 111 L118 111 C139 111 146 98 138 90", rgb(0xffd96e), 3.4);
        cv.line("M36 96 L32 110 M96 96 L100 110", rgb(0xd19a2a), 3.8);
    });
    cv.sprite()
}

pub const TRAIN_W: f32 = 408.0;
pub const TRAIN_H: f32 = 110.0;
pub const TRAIN_FRAMES: usize = 8;

/// Le petit train de Noël (tourné vers la droite).
pub fn train(scale: f32, frame: usize) -> Sprite {
    let mut cv = Canvas::scaled(TRAIN_W, TRAIN_H, scale);
    cv.ts = cv.ts.pre_translate(0.0, TRAIN_H - 92.0);
    let cv = &mut cv;
    let a = frame as f32 / TRAIN_FRAMES as f32 * 360.0 / 6.0; // six rayons
    let bob = |i: f32| (frame as f32 / TRAIN_FRAMES as f32 * TAU + i).sin() * 0.6;
    let wheel = |cv: &mut Canvas, x: f32, r: f32| {
        let y = 90.0 - r;
        cv.circle(x, y, r, rgb(0x2a1c14));
        cv.circle(x, y, r - 1.8, rgb(0xf0bb42));
        cv.circle(x, y, r - 4.0, rgb(0x8f1220));
        cv.rot(a, x, y, |cv| {
            for i in 0..3 {
                cv.rot(i as f32 * 60.0, x, y, |cv| cv.line(&format!("M{} {y} L{} {y}", x - r + 3.0, x + r - 3.0), rgb(0xf0bb42), 1.6));
            }
        });
        cv.circle(x, y, 2.4, rgb(0x2a1c14));
    };
    cv.line("M84 78 h16 M180 78 h16 M276 78 h16", rgb(0x2a1c14), 4.0);

    // Wagons
    for (i, (x, c0, c1)) in [(4.0, 0x35a061, 0x14522f), (100.0, 0xf0bb42, 0xa56f14), (196.0, 0x4b8fdd, 0x1f4a80)].into_iter().enumerate() {
        cv.at(0.0, bob(i as f32 * 2.0), |cv| {
            match i {
                0 => {
                    // Chargement de cadeaux
                    for (gx, gy, w, c, r) in [(12.0, 28.0, 24.0, 0xc81e2d, 0xffe08a), (38.0, 22.0, 26.0, 0x2a66b0, 0xffffff), (62.0, 32.0, 18.0, 0x8a45bd, 0xffe08a)] {
                        cv.rrect(gx, gy, w, 58.0 - gy, 2.0, rgb(c));
                        cv.rect(gx + w * 0.4, gy, w * 0.2, 58.0 - gy, rgb(r));
                        let bx = gx + w * 0.5;
                        cv.path(&format!("M{bx} {gy} q-8 -9 -9 -2 q0 4 9 2 q8 -9 9 -2 q0 4 -9 2 Z"), rgb(r));
                    }
                }
                1 => {
                    cv.with(Transform::from_row(0.3, 0.0, 0.0, 0.3, 114.0, -17.0), |cv| super::draw_decor(cv, Kind::Sapin, 0, 0.1, None, &Default::default()));
                }
                _ => {
                    cv.with(Transform::from_row(0.34, 0.0, 0.0, 0.34, 210.0, -6.0), |cv| super::draw_decor(cv, Kind::Bonhomme, 1, 0.1, None, &Default::default()));
                    cv.with(Transform::from_row(0.26, 0.0, 0.0, 0.26, 246.0, 16.0), |cv| super::draw_decor(cv, Kind::PainEpices, 0, 0.1, None, &Default::default()));
                }
            }
            cv.path(&format!("M{x} 52 h82 l-5 26 h-72 Z"), lin(0.0, 52.0, 0.0, 78.0, &[(0.0, c0), (1.0, c1)]));
            cv.rrect(x - 2.0, 49.0, 86.0, 6.0, 3.0, rgb(0xfff6e2));
            for k in 0..5 {
                cv.star(x + 13.0 + k as f32 * 14.0, 67.0, 4.2, 1.8, 5, 0.0, rgba(0xfff6e2, 0.95));
            }
        });
        wheel(cv, x + 20.0, 11.0);
        wheel(cv, x + 62.0, 11.0);
    }
    // Locomotive
    cv.at(0.0, bob(5.0), |cv| {
        cv.rect(292.0, 74.0, 98.0, 7.0, rgb(0x2a1c14));
        cv.path("M386 66 L406 88 L380 88 Z", lin(380.0, 66.0, 406.0, 88.0, &[(0.0, 0xf5c84c), (1.0, 0xa56f14)]));
        cv.rrect(330.0, 40.0, 56.0, 36.0, 12.0, lin(0.0, 40.0, 0.0, 76.0, &[(0.0, 0xf0626b), (0.35, 0xd32836), (1.0, 0x7d0f1c)]));
        for x in [342.0, 358.0, 374.0] {
            cv.rect(x, 40.5, 3.0, 35.0, rgb(0xf0bb42));
        }
        cv.rrect(292.0, 22.0, 42.0, 54.0, 4.0, lin(292.0, 0.0, 334.0, 0.0, &[(0.0, 0x1f7a47), (1.0, 0x0f4a2c)]));
        cv.glow(313.0, 40.0, 20.0, 0xffd76a, 0.5);
        cv.rrect(300.0, 30.0, 26.0, 20.0, 4.0, lin(0.0, 30.0, 0.0, 50.0, &[(0.0, 0xfff3b8), (1.0, 0xffc75a)]));
        cv.at(313.0, 44.0, |cv| {
            cv.circle(0.0, 0.0, 6.5, rgb(0xffdcc2));
            cv.path("M-7 1 Q0 13 7 1 Q0 6 -7 1 Z", rgb(0xffffff));
            cv.path("M-7 -3 Q0 -17 8 -3 Z", rgb(0xd32836));
            cv.line("M-7 -3 h14", rgb(0xffffff), 2.6);
        });
        cv.rrect(287.0, 15.0, 52.0, 9.0, 4.0, rgb(0xd32836));
        cv.path("M286 18 q5 -9 14 -6 q10 -6 18 -1 q12 -3 22 7 q-6 6 -12 1 q-7 6 -14 0 q-8 5 -14 0 q-8 5 -14 -1 Z", rgb(0xffffff));
        cv.path("M362 42 L359 20 L379 20 L376 42 Z", lin(359.0, 0.0, 379.0, 0.0, &[(0.0, 0x3a4150), (0.4, 0x646e80), (1.0, 0x20252e)]));
        cv.rrect(356.0, 15.0, 26.0, 7.0, 2.0, rgb(0xf0bb42));
        cv.path("M345 41 q0 -10 6 -10 q6 0 6 10 Z", rgb(0xf0bb42));
        cv.circle(388.0, 56.0, 6.0, rgb(0xf0bb42));
        cv.glow(391.0, 56.0, 15.0, 0xfff0a8, 0.8);
        cv.circle(389.0, 56.0, 3.8, rgb(0xfffbe6));
    });
    wheel(cv, 312.0, 15.0);
    wheel(cv, 348.0, 11.0);
    wheel(cv, 374.0, 11.0);
    cv.line(&format!("M{} {} L{} {}", 312.0 + (a * 6.0).to_radians().cos() * 6.0, 76.0 + (a * 6.0).to_radians().sin() * 6.0, 374.0 + (a * 6.0).to_radians().cos() * 5.0, 79.0 + (a * 6.0).to_radians().sin() * 5.0), rgb(0xe8edf2), 3.0);
    cv.sprite()
}

/// Cadeau du traîneau descendant en parachute. Même ancrage qu'un objet :
/// le bas du paquet est à 8 unités du bas de l'image.
pub fn parachute(scale: f32, variant: u8, sway: f32) -> Sprite {
    let mut cv = Canvas::scaled(200.0, 270.0, scale);
    let cv = &mut cv;
    cv.rot(sway, 100.0, 60.0, |cv| {
        cv.line("M18 78 L82 172 M62 84 L92 170 M138 84 L108 170 M182 78 L118 172", rgba(0xfdf6ea, 0.9), 1.8);
        for (i, (x0, x1)) in [(12.0, 46.0), (46.0, 82.0), (82.0, 118.0), (118.0, 154.0), (154.0, 188.0)].into_iter().enumerate() {
            let m = |x: f32| 100.0 + (x - 100.0) * 0.62;
            cv.path(
                &format!("M{x0} 80 C{} 40 {} 14 100 8 C{} 14 {} 40 {x1} 80 Q{} 68 {x0} 80 Z", x0 + 2.0, m(x0), m(x1), x1 - 2.0, (x0 + x1) / 2.0),
                if i % 2 == 0 { lin(0.0, 8.0, 0.0, 84.0, &[(0.0, 0xf0525c), (1.0, 0xb01c29)]) } else { lin(0.0, 8.0, 0.0, 84.0, &[(0.0, 0xffffff), (1.0, 0xe0dccf)]) },
            );
        }
        cv.at(35.0, 140.0, |cv| super::draw_decor(cv, Kind::Cadeau, variant, 0.0, None, &Default::default()));
    });
    cv.sprite()
}

/// Ampoule de guirlande, culot en haut, allumée.
pub fn bulb(scale: f32, c: u32) -> Sprite {
    let mut cv = Canvas::scaled(16.0, 24.0, scale);
    cv.path("M8 6 C13 8 14.5 13 13 17 C12 20.5 10 23 8 23.4 C6 23 4 20.5 3 17 C1.5 13 3 8 8 6 Z", rad(6.0, 12.0, 13.0, &[(0.0, 0xffffff), (0.35, c), (1.0, c)]));
    cv.path("M5 10 C4 13 4.4 16 5.6 18.6 C6.6 16 6.4 12 7.4 9.4 Z", rgba(0xffffff, 0.6));
    cv.rrect(4.6, 1.0, 6.8, 6.4, 1.6, lin(4.0, 0.0, 12.0, 0.0, &[(0.0, 0x1d5a38), (0.5, 0x2f8f55), (1.0, 0x12402a)]));
    cv.sprite()
}

pub const BULBS: [u32; 5] = [0xff4545, 0xffcc3d, 0x3fc2ff, 0x59e06c, 0xff79dd];

/// Cinq formes de cristaux de neige.
pub fn crystal(px: f32, kind: usize) -> Sprite {
    let mut cv = Canvas::scaled(100.0, 100.0, px / 100.0);
    let w = (150.0 / px).clamp(4.5, 9.0);
    let c = rgba(0xffffff, 0.95);
    cv.at(50.0, 50.0, |cv| match kind % 5 {
        0 => cv.flake(0.0, 0.0, 44.0, 0.0, c, w),
        1 => {
            for i in 0..6 {
                cv.rot(i as f32 * 60.0, 0.0, 0.0, |cv| {
                    cv.line("M0 0 L0 -42 M0 -22 L-10 -32 M0 -22 L10 -32", rgba(0xffffff, 0.95), w);
                    cv.circle(0.0, -42.0, w * 0.9, rgb(0xffffff));
                });
            }
            cv.circle(0.0, 0.0, 9.0, rgb(0xffffff));
        }
        2 => {
            for i in 0..6 {
                cv.rot(i as f32 * 60.0, 0.0, 0.0, |cv| {
                    cv.path("M0 -8 L8 -26 L0 -46 L-8 -26 Z", rgba(0xffffff, 0.95));
                });
            }
        }
        3 => {
            cv.star(0.0, 0.0, 30.0, 16.0, 6, 0.0, rgba(0xffffff, 0.6));
            for i in 0..6 {
                cv.rot(i as f32 * 60.0, 0.0, 0.0, |cv| cv.line("M0 0 L0 -45 M-9 -38 L0 -28 L9 -38", rgba(0xffffff, 0.95), w));
            }
        }
        _ => {
            for i in 0..6 {
                cv.rot(i as f32 * 60.0, 0.0, 0.0, |cv| {
                    cv.line("M0 0 L0 -44 M0 -14 L-12 -22 M0 -14 L12 -22 M0 -30 L-9 -38 M0 -30 L9 -38", rgba(0xffffff, 0.95), w * 0.85);
                });
            }
            cv.star(0.0, 0.0, 13.0, 11.0, 6, 0.0, rgb(0xffffff));
        }
    });
    // Liseré bleu discret : les cristaux restent visibles sur fond blanc.
    let s = cv.sprite();
    let mut o = s.clone();
    for y in 0..s.h {
        for x in 0..s.w {
            let mut a = 0;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] {
                let (u, v) = (x - dx, y - dy);
                if u >= 0 && v >= 0 && u < s.w && v < s.h {
                    a = a.max(s.px[(v * s.w + u) as usize] >> 24);
                }
            }
            let i = (y * s.w + x) as usize;
            o.px[i] = crate::gfx::over(crate::gfx::scale_px(0xff5f_86b0, a * 80 / 255), s.px[i]);
        }
    }
    o
}

/// Boule de neige écrasée.
pub fn splat(px: f32, seed: u32) -> Sprite {
    let mut cv = Canvas::scaled(100.0, 100.0, px / 100.0);
    let mut r = Rng::new(seed * 31 + 7);
    let blob = |cv: &mut Canvas, r: &mut Rng, k: f32, f: Fill| {
        let mut pb = PathBuilder::new();
        let n = 15;
        let pts: Vec<(f32, f32)> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * TAU;
                let q = k * if i % 2 == 0 { r.range(0.78, 1.18) } else { r.range(0.55, 0.72) };
                (50.0 + a.cos() * q, 50.0 + a.sin() * q)
            })
            .collect();
        let mid = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let m = mid(pts[n - 1], pts[0]);
        pb.move_to(m.0, m.1);
        for i in 0..n {
            let e = mid(pts[i], pts[(i + 1) % n]);
            pb.quad_to(pts[i].0, pts[i].1, e.0, e.1);
        }
        pb.close();
        cv.fill(&pb.finish().unwrap(), &f);
    };
    let mut r2 = r.clone();
    cv.at(1.5, 2.5, |cv| blob(cv, &mut r2, 37.0, rgba(0x5f7f9f, 0.35)));
    blob(&mut cv, &mut r, 37.0, rad(42.0, 40.0, 44.0, &[(0.0, 0xffffff), (0.6, 0xf2f8fe), (1.0, 0xcbdff1)]));
    for _ in 0..12 {
        let a = r.f() * TAU;
        let d = r.range(36.0, 47.0);
        cv.circle(50.0 + a.cos() * d, 50.0 + a.sin() * d, r.range(1.0, 3.2), rgba(0xf4f9ff, 0.95));
    }
    for _ in 0..5 {
        cv.circle(r.range(34.0, 66.0), r.range(34.0, 66.0), r.range(3.0, 7.0), rgba(0xd3e4f4, 0.6));
    }
    cv.sprite()
}

/// Boule de neige compacte.
pub fn snowball(px: f32) -> Sprite {
    let mut cv = Canvas::scaled(100.0, 100.0, px / 100.0);
    cv.circle(50.0, 50.0, 46.0, rad(36.0, 34.0, 66.0, &[(0.0, 0xffffff), (0.6, 0xe6f0fa), (1.0, 0x9db9d6)]));
    for i in 0..14 {
        cv.circle(18.0 + hash(i) * 64.0, 18.0 + hash(i + 40) * 64.0, 2.0 + hash(i + 80) * 3.0, rgba(0xc3d6ea, 0.5));
    }
    cv.sprite()
}

/// Givre d'un coin d'écran (coin haut-gauche ; à retourner pour les autres).
pub fn frost(px: u32, seed: u32) -> Sprite {
    let n = px.max(8);
    let mut cv = Canvas::scaled(300.0, 300.0, n as f32 / 300.0);
    let mut r = Rng::new(seed + 11);
    fn branch(cv: &mut Canvas, r: &mut Rng, x: f32, y: f32, a: f32, len: f32, w: f32, depth: u8) {
        let mut d = format!("M{x} {y}");
        let (mut px, mut py, mut ang) = (x, y, a);
        let steps = 7;
        for i in 0..steps {
            ang += r.range(-0.09, 0.09);
            px += ang.cos() * len / steps as f32;
            py += ang.sin() * len / steps as f32;
            d += &format!(" L{px} {py}");
            if depth > 0 && i > 0 {
                for k in [-1.0f32, 1.0] {
                    let l = len * (1.0 - i as f32 / steps as f32) * r.range(0.32, 0.52);
                    let a = ang + k * r.range(0.75, 1.0);
                    branch(cv, r, px, py, a, l, w * 0.62, depth - 1);
                }
            }
        }
        let fade = 1.0 - ((x * x + y * y).sqrt() / 330.0).min(0.85);
        cv.line(&d, rgba(0xf3faff, 0.5 * fade), w);
    }
    cv.path("M0 0 L300 0 L300 300 L0 300 Z", rada(0.0, 0.0, 215.0, &[(0.0, 0xeaf6ff, 0.62), (0.4, 0xeaf6ff, 0.28), (1.0, 0xeaf6ff, 0.0)]));
    for i in 0..9 {
        let u = i as f32 / 8.0;
        let l = 190.0 * (1.0 - u * 0.62) * r.range(0.8, 1.1);
        branch(&mut cv, &mut r, u * 230.0, 0.0, PI * 0.5 - 0.5 + u * 0.55, l * 0.72, 2.0, 2);
        branch(&mut cv, &mut r, 0.0, u * 230.0, 0.5 - u * 0.55, l * 0.72, 2.0, 2);
    }
    branch(&mut cv, &mut r, 0.0, 0.0, PI * 0.25, 215.0, 2.6, 2);
    // Grain de glace et fondu vers le centre de l'écran.
    let mut s = cv.sprite();
    for y in 0..s.h {
        for x in 0..s.w {
            let i = (y * s.w + x) as usize;
            let (u, v) = (x as f32 / s.w as f32, y as f32 / s.h as f32);
            let d = (u * u + v * v).sqrt().min(1.0);
            let edge = (1.0 - u).min(1.0 - v).clamp(0.0, 0.12) / 0.12;
            let k = (1.0 - d.powi(3)) * edge * (0.84 + 0.16 * hash((y * 7919 + x) as u32));
            s.px[i] = crate::gfx::scale_px(s.px[i], (k.clamp(0.0, 1.0) * 255.0) as u32);
        }
    }
    s
}

/// Curseur flèche : un bonnet de Noël dont la pointe est le point actif (0, 0).
pub fn cursor_arrow(px: u32) -> Sprite {
    let mut cv = Canvas::scaled(32.0, 32.0, px as f32 / 32.0);
    let body = "M1.2 1.2 L1.2 18.6 L6.2 15.6 L13.6 12.8 Z";
    cv.line("M1.2 1.2 L1.2 18.6 Q7 19 13.6 12.8 Z M8 17 L11.5 23", rgba(0x2a0a10, 0.9), 3.4);
    cv.line("M8 16 L11.4 22.6", rgb(0xd32836), 4.0);
    cv.path(body, lin(1.0, 6.0, 12.0, 16.0, &[(0.0, 0xf0525c), (0.6, 0xd32836), (1.0, 0x9c1722)]));
    cv.path("M2.6 5 L2.6 13 L5 11.6 Z", rgba(0xffffff, 0.35));
    cv.line("M1.8 18.0 Q8.6 18.2 13.2 12.6", rgb(0x7f93a8), 5.4);
    cv.line("M1.8 17.8 Q8.4 17.9 13.0 12.5", rgb(0xffffff), 4.2);
    cv.circle(12.4, 24.6, 4.6, rgb(0x5a6d82));
    cv.circle(12.4, 24.5, 3.8, rad(11.4, 23.2, 5.4, &[(0.0, 0xffffff), (1.0, 0xdde7f0)]));
    cv.sprite()
}

/// Curseur main : moufle rouge qui pointe. Point actif en (10, 1.5)/32.
pub fn cursor_hand(px: u32) -> Sprite {
    let mut cv = Canvas::scaled(32.0, 32.0, px as f32 / 32.0);
    let d = "M7.6 4.2 C7.6 0.8 12.4 0.8 12.4 4.2 L12.4 11 C17 10 23.4 11 23.4 16 L23 21.4 L8.6 21.4 C6 19 3.6 16.4 2.6 14 C1.8 11.6 4.4 10.4 6 12 L7.6 13.6 Z";
    cv.line(d, rgb(0x3a0a12), 2.6);
    cv.path(d, lin(4.0, 4.0, 22.0, 22.0, &[(0.0, 0xf0525c), (0.5, 0xd32836), (1.0, 0x9c1722)]));
    cv.line("M9.2 4.4 L9.2 11", rgba(0xffffff, 0.45), 1.4);
    cv.flake(16.0, 16.2, 3.6, 0.0, rgb(0xffffff), 0.9);
    cv.rrect(6.4, 20.6, 18.6, 7.4, 3.6, rgb(0x5a6d82));
    cv.rrect(7.2, 21.2, 17.0, 6.0, 3.0, lin(0.0, 21.0, 0.0, 28.0, &[(0.0, 0xffffff), (1.0, 0xd9e4ee)]));
    cv.sprite()
}

/// Icône du logiciel.
pub fn icon(px: u32) -> Canvas {
    let mut cv = Canvas::scaled(256.0, 256.0, px as f32 / 256.0);
    let disc = ellipse(128.0, 128.0, 124.0, 124.0).unwrap();
    cv.fill(&disc, &lin(0.0, 4.0, 0.0, 252.0, &[(0.0, 0x0f2547), (0.6, 0x24528a), (1.0, 0x6fa7d4)]));
    cv.clip(&disc, |cv| {
        for i in 0..26 {
            cv.circle(hash(i) * 256.0, hash(i + 60) * 190.0, 2.5 + hash(i + 90) * 4.0, rgba(0xffffff, 0.85));
        }
        cv.path("M-10 214 Q70 176 140 204 Q210 184 270 210 L270 270 L-10 270 Z", lin(0.0, 180.0, 0.0, 256.0, &[(0.0, 0xffffff), (1.0, 0xc3d8ec)]));
        cv.with(Transform::from_row(0.86, 0.0, 0.0, 0.86, 42.0, 12.0), |cv| super::draw_decor(cv, Kind::Sapin, 0, 0.12, None, &Default::default()));
    });
    if let Some(p) = ellipse(128.0, 128.0, 121.0, 121.0) {
        cv.stroke(&p, &rgb(0xf0bb42), 7.0);
    }
    cv
}

fn pine(cv: &mut Canvas, x: f32, y: f32, h: f32, dark: u32, light: u32, snow: f32) {
    let w = h * 0.36;
    for i in 0..4 {
        let f = i as f32 / 4.0;
        let top = y - h * (0.42 + f * 0.58);
        let bot = y - h * f * 0.72;
        let hw = w * (1.0 - f * 0.72);
        cv.path(
            &format!("M{x} {top} Q{} {} {} {bot} Q{x} {} {} {bot} Q{} {} {x} {top} Z",
                x - hw * 0.3, top + (bot - top) * 0.6, x - hw, bot + h * 0.035, x + hw, x + hw * 0.3, top + (bot - top) * 0.6),
            lin(x - hw, 0.0, x + hw, 0.0, &[(0.0, light), (1.0, dark)]),
        );
        if snow > 0.0 {
            cv.path(
                &format!("M{x} {top} Q{} {} {} {} Q{} {} {} {} Q{} {} {x} {top} Z",
                    x - hw * 0.3, top + (bot - top) * 0.55, x - hw * 0.92, bot - h * 0.012,
                    x - hw * 0.3, bot - (bot - top) * 0.12, x + hw * 0.12, top + (bot - top) * 0.62,
                    x + hw * 0.08, top + (bot - top) * 0.4),
                rgba(0xeef6ff, snow),
            );
        }
    }
}

fn cottage(cv: &mut Canvas, x: f32, y: f32, k: f32, seed: u32) {
    cv.with(Transform::from_row(k, 0.0, 0.0, k, x, y), |cv| {
        let wall = [0x5a3b33, 0x4a3f55, 0x6a4632, 0x44505f][seed as usize % 4];
        cv.rect(16.0, -74.0, 11.0, 26.0, rgb(0x3d2c2c));
        cv.path("M13 -76 q8 -7 17 0 l-2 5 l-13 0 Z", rgb(0xf2f8ff));
        for i in 0..3 {
            cv.circle(24.0 + i as f32 * 7.0, -86.0 - i as f32 * 13.0, 6.0 + i as f32 * 3.5, rgba(0xcfdcf0, 0.16));
        }
        cv.path("M-38 0 L-38 -40 L0 -70 L38 -40 L38 0 Z", lin(-38.0, 0.0, 38.0, 0.0, &[(0.0, wall), (1.0, 0x2c2530)]));
        cv.path("M-50 -34 L0 -80 L50 -34 L44 -28 L0 -64 L-44 -28 Z", lin(-50.0, -80.0, 50.0, -28.0, &[(0.0, 0xffffff), (1.0, 0xa9c0dc)]));
        for (wx, wy, w, h) in [(-27.0, -36.0, 15.0, 15.0), (12.0, -36.0, 15.0, 15.0), (-6.5, -56.0, 13.0, 11.0)] {
            cv.glow(wx + w / 2.0, wy + h / 2.0, 26.0, 0xffc65a, 0.55);
            cv.rrect(wx, wy, w, h, 2.0, lin(0.0, wy, 0.0, wy + h, &[(0.0, 0xfff2b8), (1.0, 0xffbd4d)]));
            cv.line(&format!("M{} {wy} v{h} M{wx} {} h{w}", wx + w / 2.0, wy + h / 2.0), rgb(0x4a3024), 1.6);
        }
        cv.rrect(-7.0, -24.0, 14.0, 24.0, 2.0, rgb(0x7d2a22));
        cv.circle(0.0, -14.0, 4.6, rgb(0x2a9455));
        cv.circle(0.0, -14.0, 2.2, rgb(0x7d2a22));
        cv.path("M-52 2 Q-30 -8 -8 -2 Q14 -8 30 -3 Q44 -6 54 2 Z", rgb(0xe8f1fb));
    });
}

/// Fond d'écran : village enneigé sous une aurore boréale.
pub fn wallpaper(w: u32, h: u32) -> Canvas {
    let k = (h as f32 / 1080.0).max(w as f32 / 2560.0);
    let mut out = Canvas::scaled(w as f32 / k, h as f32 / k, k);
    let (w, h) = (w as f32 / k, h as f32 / k);
    let cv = &mut out;
    let mut r = Rng::new(2025);
    cv.rect(0.0, 0.0, w, h, lin(0.0, 0.0, 0.0, h * 0.8, &[(0.0, 0x07122b), (0.42, 0x15305c), (0.75, 0x3f6699), (1.0, 0xb7a6bf)]));
    for _ in 0..340 {
        let y = r.f() * r.f() * h * 0.62;
        cv.circle(r.f() * w, y, r.range(0.5, 1.7), rgba(0xffffff, r.range(0.25, 0.95)));
    }
    for _ in 0..9 {
        let (x, y) = (r.f() * w, r.f() * h * 0.36);
        cv.glow(x, y, 13.0, 0xcfe4ff, 0.6);
        cv.star(x, y, 8.0, 1.2, 4, 0.0, rgba(0xffffff, 0.9));
    }
    // Aurore : rideaux verticaux ondulants
    for (band, (c0, c1, y0, amp)) in [(0x4dffb8u32, 0x2a7bff, 0.27f32, 0.07f32), (0x7dffcf, 0x9a5cff, 0.19, 0.05)].into_iter().enumerate() {
        let step = 5.0;
        let mut x = 0.0;
        while x < w {
            let u = x / w;
            let y = h * (y0 + amp * (u * 7.0 + band as f32 * 2.0).sin() + amp * 0.5 * (u * 17.0 + band as f32).sin());
            let len = h * (0.10 + 0.16 * noise1(x * 0.011, 3 + band as u32)) * (0.75 + 0.25 * noise1(x * 0.06, 9));
            let a = 0.19 * (0.35 + 0.65 * noise1(x * 0.02, 21 + band as u32)) * (PI * u).sin().powf(0.5);
            cv.rect(x, y - len, step + 0.6, len * 1.22, lina(0.0, y + len * 0.22, 0.0, y - len, &[(0.0, c0, 0.0), (0.2, c0, a), (0.55, c1, a * 0.5), (1.0, c1, 0.0)]));
            x += step;
        }
    }
    // Lune et traîneau
    let (mx, my, mr) = (w * 0.77, h * 0.20, h * 0.078);
    cv.glow(mx, my, mr * 3.6, 0xfff0cf, 0.5);
    cv.circle(mx, my, mr, rad(mx - mr * 0.3, my - mr * 0.3, mr * 1.6, &[(0.0, 0xfffdf2), (0.7, 0xfbeecb), (1.0, 0xe3cfa2)]));
    for (dx, dy, q) in [(-0.35, 0.1, 0.2), (0.2, -0.38, 0.13), (0.33, 0.3, 0.17), (-0.05, 0.52, 0.1)] {
        cv.circle(mx + dx * mr, my + dy * mr, q * mr, rgba(0xd9c594, 0.42));
    }
    let sil = {
        let mut s = sleigh((mr * 1.9 / SLEIGH_W) * k, 2);
        for p in s.px.iter_mut() {
            let a = *p >> 24;
            *p = crate::gfx::scale_px(0xff14_1b33, a);
        }
        s
    };
    cv.paste(&sil, ((mx - mr * 1.0) * k) as i32, ((my - mr * 0.16) * k) as i32, 1.0);

    // Montagnes
    for (i, (y0, a, f, c0, c1)) in [(0.60f32, 0.20f32, 0.0033f32, 0x5f82b3u32, 0x86a3c9u32), (0.68, 0.15, 0.0052, 0x3f6296, 0x7294bf)].into_iter().enumerate() {
        let ridge = |x: f32| {
            let n = noise1(x * f, 40 + i as u32) * 0.7 + noise1(x * f * 3.1, 50 + i as u32) * 0.22 + noise1(x * f * 9.0, 60 + i as u32) * 0.08;
            h * (y0 - a * (n - 0.35))
        };
        let mut pb = PathBuilder::new();
        let mut cap = PathBuilder::new();
        pb.move_to(0.0, h);
        cap.move_to(0.0, ridge(0.0));
        let mut x = 0.0;
        while x <= w + 8.0 {
            pb.line_to(x, ridge(x));
            cap.line_to(x, ridge(x));
            x += 8.0;
        }
        pb.line_to(w + 8.0, h);
        pb.close();
        while x >= -8.0 {
            cap.line_to(x, ridge(x) + h * 0.018 + h * 0.05 * noise1(x * 0.045, 70 + i as u32));
            x -= 8.0;
        }
        cap.close();
        cv.fill(&pb.finish().unwrap(), &lin(0.0, h * (y0 - a), 0.0, h * 0.85, &[(0.0, c0), (1.0, c1)]));
        cv.fill(&cap.finish().unwrap(), &rgba(0xf0f7ff, 0.72));
    }
    // Collines, forêts et village
    let hill = |cv: &mut Canvas, y: f32, a: f32, f: f32, sd: u32, c0: u32, c1: u32| {
        let mut pb = PathBuilder::new();
        pb.move_to(0.0, h);
        let mut x = 0.0;
        while x <= w + 12.0 {
            pb.line_to(x, h * (y - a * noise1(x * f, sd)));
            x += 12.0;
        }
        pb.line_to(w + 12.0, h);
        pb.close();
        cv.fill(&pb.finish().unwrap(), &lin(0.0, h * (y - a), 0.0, h * (y + 0.16), &[(0.0, c0), (1.0, c1)]));
    };
    hill(cv, 0.74, 0.05, 0.004, 80, 0xa9c3e2, 0x6f93c0);
    for _ in 0..150 {
        let x = r.f() * w;
        let y = h * (0.745 - 0.05 * noise1(x * 0.004, 80)) + r.range(0.0, 10.0);
        pine(cv, x, y, r.range(28.0, 58.0), 0x1d3d5f, 0x2f5a80, 0.35);
    }
    hill(cv, 0.82, 0.06, 0.0031, 81, 0xc9dcf2, 0x86a6cf);
    let gy = |x: f32| h * (0.82 - 0.06 * noise1(x * 0.0031, 81));
    for i in 0..46 {
        let x = r.f() * w;
        if (0.26..0.66).contains(&(x / w)) && i % 5 != 0 {
            continue;
        }
        pine(cv, x, gy(x) + 14.0, r.range(70.0, 130.0), 0x12304a, 0x24506e, 0.6);
    }
    for (i, u) in [0.325f32, 0.385, 0.44, 0.555, 0.62].into_iter().enumerate() {
        let x = u * w;
        cottage(cv, x, gy(x) + 22.0 + (i % 2) as f32 * 16.0, 0.95 + (i % 3) as f32 * 0.12, i as u32);
    }
    // Église
    let (cx, cy) = (w * 0.492, gy(w * 0.492) + 18.0);
    cv.at(cx, cy, |cv| {
        cv.path("M-16 0 L-16 -96 L16 -96 L16 0 Z", lin(-16.0, 0.0, 16.0, 0.0, &[(0.0, 0x6b6078), (1.0, 0x373248)]));
        cv.path("M-22 -92 L0 -160 L22 -92 Z", lin(-22.0, -150.0, 22.0, -92.0, &[(0.0, 0xffffff), (1.0, 0x9db6d6)]));
        cv.glow(0.0, -166.0, 26.0, 0xffe07a, 0.8);
        cv.star(0.0, -166.0, 9.0, 3.8, 5, 0.0, rgb(0xffe07a));
        cv.glow(0.0, -70.0, 30.0, 0xffc65a, 0.6);
        cv.path("M-6 -58 L-6 -74 Q0 -84 6 -74 L6 -58 Z", rgb(0xffdf8a));
        cv.path("M-6 0 L-6 -20 Q0 -30 6 -20 L6 0 Z", rgb(0x7d2a22));
        cv.path("M-34 3 Q-10 -7 8 -3 Q22 -7 36 3 Z", rgb(0xe8f1fb));
    });
    hill(cv, 0.93, 0.08, 0.0024, 82, 0xeaf3fd, 0xa8c2e2);
    let gy = |x: f32| h * (0.93 - 0.08 * noise1(x * 0.0024, 82));
    let base = gy(w * 0.13) + 8.0;
    let ts = 1.45;
    cv.with(Transform::from_row(ts, 0.0, 0.0, ts, w * 0.13 - 100.0 * ts, base - 252.0 * ts), |cv| {
        cv.glow(100.0, 130.0, 170.0, 0xffd98a, 0.28);
        super::draw_decor(cv, Kind::Sapin, 0, 0.1, None, &Default::default());
    });
    cv.with(Transform::from_row(1.0, 0.0, 0.0, 1.0, w * 0.235, gy(w * 0.255) - 184.0), |cv| {
        super::draw_decor(cv, Kind::Bonhomme, 0, 0.1, None, &Default::default())
    });
    for (u, s) in [(0.015f32, 300.0f32), (0.86, 250.0), (0.925, 340.0), (0.99, 290.0)] {
        pine(cv, u * w, gy(u * w) + 26.0, s, 0x0c2338, 0x1d4a5c, 0.85);
    }
    for (u, v) in [(0.095f32, 0u8), (0.172, 1), (0.196, 2)] {
        let x = u * w;
        cv.with(Transform::from_row(0.56, 0.0, 0.0, 0.56, x, gy(x) - 58.0), |cv| super::draw_decor(cv, Kind::Cadeau, v, 0.0, None, &Default::default()));
    }
    hill(cv, 1.0, 0.055, 0.003, 83, 0xffffff, 0xc9dcf2);
    for _ in 0..130 {
        cv.circle(r.f() * w, r.f() * h, r.range(1.2, 4.0), rgba(0xffffff, r.range(0.25, 0.8)));
    }
    out
}
