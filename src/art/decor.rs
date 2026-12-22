//! Les objets à poser sur le bureau. Chaque dessin est une fonction du temps
//! `t` (0..1) dont la boucle est continue.

use super::{Countdown, Kind};
use crate::canvas::*;
use crate::gfx::hash;
use crate::text::{Align, Font};
use std::f32::consts::TAU;
use tiny_skia::Transform;

fn s(t: f32, k: f32) -> f32 {
    (t * TAU * k).sin()
}
/// Clignement : vrai pendant un court instant de la boucle.
fn blink(t: f32) -> bool {
    (0.62..0.68).contains(&t)
}

const LIGHTS: [u32; 5] = [0xff4d4d, 0xffd34d, 0x4dd2ff, 0x6df27a, 0xff8be0];

pub fn draw(cv: &mut Canvas, k: Kind, v: u8, t: f32, act: Option<f32>, cd: &Countdown) {
    match k {
        Kind::Sapin => sapin(cv, v, t, act),
        Kind::SapinNeige => sapin_neige(cv),
        Kind::Bonhomme => bonhomme(cv, v, t, act),
        Kind::Cadeau => cadeau(cv, v, t, act),
        Kind::PereNoel => pere_noel(cv, t),
        Kind::Renne => renne(cv, t),
        Kind::Lutin => lutin(cv, v, t),
        Kind::Pingouin => pingouin(cv, v, t),
        Kind::PainEpices => pain_epices(cv, t),
        Kind::Maison => maison(cv, t),
        Kind::SucreOrge => sucre(cv, v),
        Kind::BouleNeige => boule_neige(cv, v, t, act),
        Kind::Cheminee => cheminee(cv, t),
        Kind::Lanterne => lanterne(cv, v, t),
        Kind::Chocolat => chocolat(cv, v, t),
        Kind::CasseNoisette => casse_noisette(cv, v, t),
        Kind::Couronne => couronne(cv, t),
        Kind::Chaussette => chaussette(cv, v, t),
        Kind::Cloches => cloches(cv, t, act),
        Kind::BouleNoel => boule_noel(cv, v, t),
        Kind::Compte => compte(cv, t, cd),
    }
}

/// Bord inférieur festonné d'un étage de sapin.
fn tier(cx: f32, top: f32, bot: f32, hw: f32, n: usize, sag: f32) -> String {
    let h = bot - top;
    let mut p = format!(
        "M{cx} {top} Q{} {} {} {bot} ",
        cx - hw * 0.28,
        top + h * 0.66,
        cx - hw
    );
    let step = hw * 2.0 / n as f32;
    for i in 0..n {
        let x0 = cx - hw + step * i as f32;
        p += &format!("Q{} {} {} {} ", x0 + step * 0.5, bot + sag, x0 + step, bot - if i + 1 == n { 0.0 } else { 2.0 });
    }
    p += &format!("Q{} {} {cx} {top} Z", cx + hw * 0.28, top + h * 0.66);
    p
}

fn holly(cv: &mut Canvas, x: f32, y: f32, k: f32) {
    cv.with(Transform::from_row(k, 0.0, 0.0, k, x, y), |cv| {
        for (r, c) in [(-28.0, 0x1f7a45), (208.0, 0x2a9455)] {
            cv.rot(r, 0.0, 0.0, |cv| {
                cv.path("M0 0 Q4 -7 8 -6 Q11 -9 15 -6 Q19 -7 24 0 Q19 7 15 6 Q11 9 8 6 Q4 7 0 0 Z", rgb(c));
                cv.line("M2 0 L21 0", rgba(0x0f4f2b, 0.7), 1.2);
            });
        }
        for (bx, by) in [(-3.0, 3.0), (4.0, 3.5), (0.5, -3.0)] {
            cv.circle(bx, by, 4.2, rad(bx - 1.2, by - 1.4, 5.0, &[(0.0, 0xff7a70), (0.5, 0xd8232f), (1.0, 0x9c1420)]));
        }
    });
}

fn bow(cv: &mut Canvas, x: f32, y: f32, k: f32, c: [u32; 3]) {
    cv.with(Transform::from_row(k, 0.0, 0.0, k, x, y), |cv| {
        cv.path("M-3 3 L-19 30 L-10 28 L-6 34 L4 6 Z", rgb(c[2]));
        cv.path("M3 3 L19 30 L10 28 L6 34 L-4 6 Z", rgb(c[1]));
        cv.path("M0 0 C-12 -20 -34 -20 -33 -2 C-34 14 -14 12 0 0 Z", lin(-34.0, -16.0, 0.0, 8.0, &[(0.0, c[0]), (1.0, c[1])]));
        cv.path("M0 0 C12 -20 34 -20 33 -2 C34 14 14 12 0 0 Z", lin(34.0, -16.0, 0.0, 8.0, &[(0.0, c[0]), (1.0, c[1])]));
        cv.path("M-6 -1 C-14 -10 -26 -11 -26 -3 C-26 5 -14 5 -6 -1 Z", rgb(c[2]));
        cv.path("M6 -1 C14 -10 26 -11 26 -3 C26 5 14 5 6 -1 Z", rgb(c[2]));
        cv.rrect(-7.0, -8.0, 14.0, 15.0, 5.0, lin(0.0, -8.0, 0.0, 8.0, &[(0.0, c[0]), (1.0, c[1])]));
    });
}

const RED_BOW: [u32; 3] = [0xf2505a, 0xc81e2d, 0x8f1220];

fn sapin(cv: &mut Canvas, v: u8, t: f32, act: Option<f32>) {
    let (g0, g1, g2) = match v % 3 {
        0 => (0x0f4a32, 0x1d7a4c, 0x43ab66),
        1 => (0x11455a, 0x1f7584, 0x57b9b4),
        _ => (0x9fb8c8, 0xd6e4ec, 0xffffff),
    };
    cv.shadow(100.0, 251.0, 66.0, 8.0);
    cv.rect(91.0, 205.0, 18.0, 24.0, lin(91.0, 0.0, 109.0, 0.0, &[(0.0, 0x4a2c1a), (0.5, 0x7a4b2c), (1.0, 0x4a2c1a)]));
    cv.path("M72 218 L128 218 L121 252 L79 252 Z", lin(72.0, 0.0, 128.0, 0.0, &[(0.0, 0x8f1220), (0.4, 0xd0303c), (1.0, 0x7d0f1c)]));
    cv.rrect(69.0, 214.0, 62.0, 9.0, 4.0, lin(0.0, 214.0, 0.0, 223.0, &[(0.0, 0xffe08a), (1.0, 0xc98a1f)]));

    let tiers = [(118.0, 212.0, 88.0, 7), (82.0, 166.0, 69.0, 6), (50.0, 122.0, 51.0, 5), (22.0, 78.0, 33.0, 4)];
    for (i, &(top, bot, hw, n)) in tiers.iter().enumerate() {
        if i > 0 {
            cv.path(&tier(100.0, top + 6.0, bot + 9.0, hw * 0.96, n, 9.0), rgba(0x06281c, 0.35));
        }
        cv.path(&tier(100.0, top, bot, hw, n, 9.0), lin(100.0 - hw, bot, 100.0 + hw * 0.5, top, &[(0.0, g0), (0.55, g1), (1.0, g2)]));
        // Reflets sur les aiguilles
        for j in 0..5 {
            let f = (j as f32 + 0.5) / 5.0 - 0.5;
            let x = 100.0 + f * hw * 1.4;
            let y = bot - 12.0 - (1.0 - f.abs() * 2.0) * (bot - top) * 0.32;
            cv.line(&format!("M{x} {y} q{} 6 {} 12", f * 6.0, f * 16.0), rgba(g2, 0.35), 2.0);
        }
        // Guirlande dorée
        let gy = bot - (bot - top) * 0.33;
        let gx = hw * 0.62;
        let d = format!("M{} {} Q100 {} {} {}", 100.0 - gx, gy, gy + 22.0, 100.0 + gx, gy - 6.0);
        cv.line(&d, rgb(0xb97a15), 4.6);
        cv.line(&d, rgb(0xffd978), 2.6);
    }
    let balls = [
        (40.0, 200.0, 0), (72.0, 204.0, 1), (104.0, 208.0, 2), (136.0, 203.0, 0), (166.0, 199.0, 1),
        (57.0, 157.0, 2), (88.0, 163.0, 0), (120.0, 162.0, 1), (147.0, 155.0, 2),
        (72.0, 114.0, 1), (101.0, 119.0, 2), (130.0, 113.0, 0), (86.0, 73.0, 0), (114.0, 74.0, 2),
    ];
    let bc = [[0xff8a80u32, 0xd9222f, 0x8a0f1c], [0xfff0b0, 0xe8b23a, 0x9a6512], [0xa8e4ff, 0x2f8fd0, 0x14507c]];
    for &(x, y, c) in &balls {
        let c = bc[c];
        cv.circle(x, y, 7.6, rad(x - 2.4, y - 2.6, 10.0, &[(0.0, c[0]), (0.45, c[1]), (1.0, c[2])]));
        cv.circle(x - 2.6, y - 2.9, 1.7, rgba(0xffffff, 0.85));
    }
    let lamps = [
        (56.0, 186.0), (86.0, 190.0), (120.0, 189.0), (149.0, 184.0), (70.0, 142.0), (102.0, 148.0), (133.0, 142.0),
        (84.0, 100.0), (116.0, 101.0), (100.0, 60.0), (32.0, 211.0), (170.0, 211.0),
    ];
    for (i, &(x, y)) in lamps.iter().enumerate() {
        let c = LIGHTS[i % 5];
        let on = match act {
            Some(a) => 0.6 + 0.4 * s(a * 9.0 + i as f32 * 0.21, 1.0),
            None => 0.55 + 0.45 * s(t + i as f32 * 0.37, 1.0 + (i % 2) as f32),
        };
        cv.glow(x, y, 14.0, c, 0.75 * on);
        cv.circle(x, y, 3.3, rgb(c));
        cv.circle(x, y, 1.7, rgba(0xffffff, 0.35 + 0.6 * on));
    }
    let p = 0.75 + 0.25 * s(t, 1.0);
    cv.glow(100.0, 21.0, 34.0, 0xffe27a, 0.6 * p);
    cv.star(100.0, 21.0, 18.0, 7.6, 5, 0.0, lin(84.0, 4.0, 116.0, 38.0, &[(0.0, 0xfff6c9), (0.5, 0xffcf45), (1.0, 0xd9861a)]));
    cv.star(100.0, 21.0, 9.0, 4.0, 5, 0.0, rgba(0xffffff, 0.5));
}

fn sapin_neige(cv: &mut Canvas) {
    cv.shadow(85.0, 211.0, 56.0, 8.0);
    cv.rect(77.0, 180.0, 16.0, 32.0, lin(77.0, 0.0, 93.0, 0.0, &[(0.0, 0x4a2c1a), (0.5, 0x7a4b2c), (1.0, 0x4a2c1a)]));
    let tiers = [(98.0, 190.0, 76.0, 6), (64.0, 146.0, 60.0, 5), (34.0, 104.0, 44.0, 4), (8.0, 64.0, 28.0, 3)];
    for &(top, bot, hw, n) in &tiers {
        cv.path(&tier(85.0, top, bot, hw, n, 9.0), lin(85.0 - hw, bot, 85.0 + hw * 0.4, top, &[(0.0, 0x123f3a), (0.6, 0x1f665a), (1.0, 0x3b8f79)]));
        // Manteau de neige posé sur les branches
        let h = bot - top;
        let d = format!(
            "M85 {top} Q{} {} {} {} q4 5 9 -2 q5 9 {} -3 q6 9 {} 0 q5 8 {} 2 q5 6 9 -2 Q{} {} 85 {top} Z",
            85.0 - hw * 0.26, top + h * 0.62, 85.0 - hw * 0.93, bot - 5.0,
            hw * 0.42, hw * 0.42, hw * 0.42,
            85.0 + hw * 0.28, top + h * 0.62
        );
        cv.path(&d, lin(85.0 - hw, 0.0, 85.0 + hw, 0.0, &[(0.0, 0xd3e3f2), (0.55, 0xffffff), (1.0, 0xbfd3e8)]));
        cv.path(&tier(85.0 - 4.0, top + h * 0.3, bot - h * 0.18, hw * 0.34, 2, 5.0), rgba(0x2b7a68, 0.55));
    }
    cv.path("M22 212 Q40 198 60 206 Q85 194 108 206 Q130 197 148 212 Z", lin(0.0, 198.0, 0.0, 213.0, &[(0.0, 0xffffff), (1.0, 0xc9dcef)]));
}

fn snow_ball(cv: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32) {
    cv.with(Transform::from_row(1.0, 0.0, 0.0, ry / rx, x, y), |cv| {
        cv.circle(0.0, 0.0, rx, rad(-rx * 0.3, -rx * 0.35, rx * 1.45, &[(0.0, 0xffffff), (0.5, 0xf1f7fd), (0.8, 0xc4d8ec), (1.0, 0x9fbbd8)]));
    });
}

fn bonhomme(cv: &mut Canvas, v: u8, t: f32, act: Option<f32>) {
    let (sc, sd) = match v % 3 {
        0 => (0xd6303c, 0x9c1722),
        1 => (0x2b9b5b, 0x176a3a),
        _ => (0x3b7fd0, 0x23508c),
    };
    cv.shadow(85.0, 191.0, 58.0, 8.0);
    let sway = s(t, 1.0);
    // Bras gauche
    cv.line("M46 118 Q28 112 14 96 M22 104 L10 106 M18 100 L19 88", rgb(0x5a3a22), 4.4);
    snow_ball(cv, 85.0, 148.0, 47.0, 44.0);
    // Bras droit qui salue
    let wave = act.map_or(9.0 * s(t, 2.0), |a| 24.0 * s(a, 4.0));
    cv.rot(wave, 122.0, 116.0, |cv| {
        cv.line("M122 116 Q140 106 151 84 M147 92 L160 88 M150 86 L145 74", rgb(0x5a3a22), 4.4);
    });
    snow_ball(cv, 85.0, 103.0, 35.0, 31.0);
    for y in [102.0, 134.0, 156.0] {
        cv.circle(85.0, y + 12.0, 4.2, rgb(0x26303c));
        cv.circle(83.8, y + 10.6, 1.3, rgba(0xffffff, 0.6));
    }
    cv.rot(sway * 2.2, 85.0, 88.0, |cv| {
        snow_ball(cv, 85.0, 64.0, 29.0, 27.0);
        cv.ellipse(66.0, 72.0, 5.4, 3.6, rgba(0xff8f8f, 0.55));
        cv.ellipse(104.0, 72.0, 5.4, 3.6, rgba(0xff8f8f, 0.55));
        for x in [75.0, 95.0] {
            if blink(t) {
                cv.line(&format!("M{} 60 q3.5 3 7 0", x - 3.5), rgb(0x26303c), 2.4);
            } else {
                cv.ellipse(x, 59.0, 3.6, 4.4, rgb(0x26303c));
                cv.circle(x - 1.0, 57.4, 1.3, rgb(0xffffff));
            }
        }
        cv.path("M84 64 Q100 65 113 71 Q99 73 84 71 Q81 67.5 84 64 Z", lin(84.0, 64.0, 100.0, 73.0, &[(0.0, 0xffa24d), (1.0, 0xe2661a)]));
        cv.line("M74 78 Q85 87 97 78", rgb(0x26303c), 2.6);
        // Chapeau (soulevé quand il salue)
        let lift = act.map_or(0.0, |a| (a * std::f32::consts::PI).sin() * 20.0);
        cv.with(Transform::from_translate(0.0, -lift).pre_concat(Transform::from_rotate_at(-7.0 - lift * 0.6, 85.0, 42.0)), |cv| {
            cv.path("M62 40 L65 8 Q85 1 105 8 L108 40 Z", lin(62.0, 0.0, 108.0, 0.0, &[(0.0, 0x1d2430), (0.4, 0x3c4759), (1.0, 0x161b25)]));
            cv.path("M63 30 L107 30 L108 40 L62 40 Z", rgb(sc));
            cv.ellipse(85.0, 41.0, 35.0, 6.0, rgb(0x232b38));
            cv.ellipse(85.0, 39.6, 32.0, 4.2, rgb(0x3a4456));
            cv.path("M62 39 L63 30 L107 30 L108 39 Q85 45 62 39 Z", lin(62.0, 0.0, 108.0, 0.0, &[(0.0, sd), (0.4, sc), (1.0, sd)]));
            holly(cv, 98.0, 33.0, 0.62);
        });
    });
    // Écharpe
    cv.path("M57 84 Q85 98 113 84 L115 93 Q85 109 55 93 Z", lin(55.0, 0.0, 115.0, 0.0, &[(0.0, sd), (0.45, sc), (1.0, sd)]));
    cv.rot(3.0 * sway, 100.0, 95.0, |cv| {
        cv.path("M93 94 L109 91 L116 128 L99 131 Z", lin(93.0, 0.0, 116.0, 0.0, &[(0.0, sc), (1.0, sd)]));
        cv.line("M96 106 L112 103 M98 118 L114 115", rgb(0xfff3e0), 3.2);
        cv.line("M100 131 L101 137 M105 130 L106 136 M110 129 L111 135 M115 128 L116 134", rgb(sc), 2.2);
    });
    cv.path("M34 193 Q50 181 70 187 Q90 180 108 187 Q126 182 138 193 Z", lin(0.0, 181.0, 0.0, 194.0, &[(0.0, 0xffffff), (1.0, 0xc6d9ec)]));
}

fn cadeau(cv: &mut Canvas, v: u8, t: f32, act: Option<f32>) {
    let (b, r): ([u32; 3], [u32; 3]) = match v % 5 {
        0 => ([0xe2434e, 0xc01f2d, 0x8a1220], [0xffe9a8, 0xe9b43c, 0xa87316]),
        1 => ([0x36a365, 0x1f7a47, 0x0f4d2b], [0xf2505a, 0xc81e2d, 0x8f1220]),
        2 => ([0x4b8fdd, 0x2a66b0, 0x173f74], [0xffffff, 0xd9e5f0, 0x9db4ca]),
        3 => ([0xfdf3e0, 0xf0dcb8, 0xc7a877], [0xe2434e, 0xc01f2d, 0x8a1220]),
        _ => ([0x9258c4, 0x6d36a0, 0x431d6a], [0xffe9a8, 0xe9b43c, 0xa87316]),
    };
    let hop = if act.is_none() && (0.8..0.98).contains(&t) { ((t - 0.8) / 0.18 * TAU * 2.0).sin() * 2.6 } else { 0.0 };
    let open = act.map_or(0.0, |a| {
        if a < 0.18 { a / 0.18 } else if a > 0.86 { (1.0 - a) / 0.14 } else { 1.0 }
    });
    cv.shadow(65.0, 121.0, 52.0, 7.0);
    cv.rot(hop, 65.0, 122.0, |cv| {
        if open > 0.0 {
            // Lumière et surprises qui sortent de la boîte
            cv.path("M22 62 L108 62 L124 0 L6 0 Z", lina(0.0, 62.0, 0.0, 0.0, &[(0.0, 0xfff3b8, 0.85 * open), (1.0, 0xfff3b8, 0.0)]));
            let a = act.unwrap_or(0.0);
            let rise = open * 34.0;
            cv.star(44.0, 66.0 - rise, 10.0, 4.4, 5, a * 5.0, rgb(0xffd24a));
            cv.at(66.0, 62.0 - rise * 0.9, |cv| teddy(cv));
            cv.flake(90.0, 64.0 - rise, 9.0, a * 4.0, rgb(0xbfe6ff), 1.8);
        }
        cv.rect(17.0, 58.0, 96.0, 64.0, lin(17.0, 0.0, 113.0, 0.0, &[(0.0, b[1]), (0.35, b[0]), (1.0, b[2])]));
        for i in 0..18 {
            let (hx, hy) = (hash(i * 3 + 1), hash(i * 3 + 2));
            let (x, y) = (24.0 + hx * 82.0, 68.0 + hy * 48.0);
            if (x - 65.0).abs() > 14.0 {
                if v % 2 == 0 {
                    cv.circle(x, y, 2.5, rgba(r[0], 0.6));
                } else {
                    cv.star(x, y, 4.0, 1.7, 5, hx, rgba(r[0], 0.65));
                }
            }
        }
        cv.rect(17.0, 58.0, 96.0, 9.0, rgba(0x000000, 0.18));
        cv.rect(56.0, 58.0, 18.0, 64.0, lin(56.0, 0.0, 74.0, 0.0, &[(0.0, r[1]), (0.4, r[0]), (1.0, r[1])]));
        cv.with(Transform::from_translate(open * 26.0, -open * 30.0).pre_concat(Transform::from_rotate_at(open * 34.0, 113.0, 60.0)), |cv| {
            cv.rrect(11.0, 39.0, 108.0, 22.0, 3.0, lin(11.0, 0.0, 119.0, 0.0, &[(0.0, b[1]), (0.35, b[0]), (1.0, b[2])]));
            cv.rrect(11.0, 39.0, 108.0, 5.0, 2.5, rgba(0xffffff, 0.22));
            cv.rect(54.0, 39.0, 22.0, 22.0, lin(54.0, 0.0, 76.0, 0.0, &[(0.0, r[1]), (0.4, r[0]), (1.0, r[1])]));
            bow(cv, 65.0, 33.0, 0.92, r);
        });
    });
}

fn teddy(cv: &mut Canvas) {
    for x in [-10.0, 10.0] {
        cv.circle(x, -11.0, 5.4, rgb(0x9a6234));
        cv.circle(x, -11.0, 2.8, rgb(0xe0b184));
    }
    cv.circle(0.0, 0.0, 14.0, rad(-4.0, -5.0, 18.0, &[(0.0, 0xc98a52), (1.0, 0x8f5829)]));
    cv.ellipse(0.0, 5.0, 6.6, 5.0, rgb(0xe9c49c));
    cv.ellipse(0.0, 3.0, 2.6, 1.9, rgb(0x33200f));
    cv.circle(-5.0, -2.0, 1.9, rgb(0x33200f));
    cv.circle(5.0, -2.0, 1.9, rgb(0x33200f));
}

fn santa_hat(cv: &mut Canvas, x: f32, y: f32, k: f32, tip: f32) {
    // Origine : milieu du bas de la fourrure.
    cv.with(Transform::from_row(k, 0.0, 0.0, k, x, y), |cv| {
        cv.path(&format!("M-27 -4 C-26 -30 -6 -46 12 -40 C26 -36 34 -24 {} {} C28 -22 24 -18 25 -4 Z", 35.0 + tip, -8.0 + tip * 0.3),
            lin(-26.0, -40.0, 30.0, 0.0, &[(0.0, 0xf0525c), (0.5, 0xcf2330), (1.0, 0x961521)]));
        cv.line("M4 -36 Q16 -30 21 -16", rgba(0x7d0f1a, 0.45), 2.0);
        cv.circle(36.0 + tip, -5.0 + tip * 0.3, 7.4, rad(33.0 + tip, -8.0, 11.0, &[(0.0, 0xffffff), (1.0, 0xcfdce9)]));
        cv.rrect(-31.0, -9.0, 61.0, 14.0, 7.0, lin(0.0, -9.0, 0.0, 5.0, &[(0.0, 0xffffff), (1.0, 0xd3dfea)]));
    });
}

fn pere_noel(cv: &mut Canvas, t: f32) {
    cv.shadow(85.0, 196.0, 56.0, 8.0);
    let b = s(t, 1.0) * 1.2;
    // Hotte
    cv.path("M24 178 C8 150 12 112 34 100 L58 108 L62 182 Z", lin(14.0, 100.0, 60.0, 180.0, &[(0.0, 0xb98348), (1.0, 0x75481f)]));
    cv.line("M30 104 q10 6 24 4", rgb(0xf0d28a), 3.6);
    cv.at(30.0, 95.0, |cv| cv.with(Transform::from_scale(0.72, 0.72), |cv| teddy(cv)));
    // Bottes
    for (x, d) in [(65.0, -1.0), (104.0, 1.0)] {
        cv.path(&format!("M{} 168 L{} 168 L{} 187 Q{} 197 {} 197 L{} 197 Z", x - 13.0, x + 13.0, x + 13.0, x + 13.0 + d * 6.0, x + d * 8.0, x - 13.0), rgb(0x2a2f3a));
        cv.rrect(x - 15.0, 162.0, 30.0, 10.0, 5.0, rgb(0xf6fafe));
    }
    cv.path(&format!("M85 {} C118 {} 134 134 128 166 Q85 178 42 166 C36 134 52 {} 85 {} Z", 88.0 + b, 88.0 + b, 88.0 + b, 88.0 + b),
        rad(74.0, 118.0, 74.0, &[(0.0, 0xec4853), (0.55, 0xc9222f), (1.0, 0x8e1420)]));
    cv.path("M43 160 Q85 174 127 160 L129 171 Q85 185 41 171 Z", lin(0.0, 160.0, 0.0, 180.0, &[(0.0, 0xffffff), (1.0, 0xcfdce9)]));
    cv.path("M79 96 L91 96 L92 168 L78 168 Z", rgb(0xf4f8fc));
    cv.path("M42 138 Q85 152 128 138 L128 150 Q85 164 41 150 Z", rgb(0x272c37));
    cv.rrect(74.0, 141.0, 22.0, 19.0, 4.0, rgb(0xf0bb42));
    cv.rrect(79.0, 146.0, 12.0, 9.0, 2.0, rgb(0x272c37));
    // Bras gauche
    cv.path("M50 106 C36 114 30 130 36 146 L52 142 C50 130 54 122 60 118 Z", lin(32.0, 106.0, 58.0, 146.0, &[(0.0, 0xdd3642), (1.0, 0x96151f)]));
    cv.rrect(31.0, 139.0, 25.0, 9.0, 4.5, rgb(0xf6fafe));
    cv.circle(44.0, 153.0, 8.6, rgb(0x2f8f55));
    // Bras droit qui salue
    cv.rot(11.0 * s(t, 2.0), 118.0, 116.0, |cv| {
        cv.path("M108 104 C124 104 136 96 143 78 L157 86 C152 108 138 124 118 126 Z", lin(108.0, 124.0, 150.0, 80.0, &[(0.0, 0xa81a27), (1.0, 0xe8434e)]));
        cv.rot(28.0, 150.0, 80.0, |cv| cv.rrect(138.0, 74.0, 24.0, 9.0, 4.5, rgb(0xf6fafe)));
        cv.circle(155.0, 70.0, 9.0, rgb(0x2f8f55));
        cv.ellipse(147.0, 70.0, 3.6, 5.4, rgb(0x2f8f55));
    });
    cv.at(0.0, b, |cv| {
        // Barbe, visage
        cv.path("M54 62 C48 84 58 116 85 124 C112 116 122 84 116 62 Z", rad(80.0, 80.0, 50.0, &[(0.0, 0xffffff), (0.7, 0xf0f6fb), (1.0, 0xc8d6e4)]));
        cv.line("M68 92 q4 10 0 18 M85 98 q3 9 0 18 M102 92 q-4 10 0 18", rgba(0xb4c5d6, 0.8), 2.2);
        cv.ellipse(85.0, 64.0, 26.0, 23.0, rad(80.0, 58.0, 30.0, &[(0.0, 0xffdcc2), (1.0, 0xf0b592)]));
        cv.ellipse(68.0, 71.0, 6.4, 4.8, rgba(0xf26d6d, 0.6));
        cv.ellipse(102.0, 71.0, 6.4, 4.8, rgba(0xf26d6d, 0.6));
        for x in [75.0, 95.0] {
            if blink(t) {
                cv.line(&format!("M{} 62 q3.5 3 7 0", x - 3.5), rgb(0x2c2320), 2.3);
            } else {
                cv.ellipse(x, 62.0, 3.1, 3.9, rgb(0x2c2320));
                cv.circle(x - 0.9, 60.6, 1.1, rgb(0xffffff));
            }
        }
        cv.line("M69 53 q5 -5 11 -2 M90 51 q6 -3 11 2", rgb(0xffffff), 4.2);
        cv.path("M85 78 C74 70 60 76 57 88 C68 92 80 90 85 82 C90 90 102 92 113 88 C110 76 96 70 85 78 Z", lin(0.0, 74.0, 0.0, 92.0, &[(0.0, 0xffffff), (1.0, 0xdbe6f0)]));
        cv.path("M79 87 Q85 95 91 87 Q85 89 79 87 Z", rgb(0xb23a3a));
        cv.ellipse(85.0, 73.0, 6.2, 5.0, rad(83.0, 71.0, 8.0, &[(0.0, 0xffb9a0), (1.0, 0xe57a68)]));
        santa_hat(cv, 85.0, 48.0, 1.06, 2.0 * s(t, 1.0));
    });
}

fn renne(cv: &mut Canvas, t: f32) {
    cv.shadow(75.0, 186.0, 48.0, 7.0);
    let fur = |x: f32, y: f32, r: f32| rad(x - r * 0.3, y - r * 0.3, r * 1.4, &[(0.0, 0xb9804b), (0.6, 0x91592c), (1.0, 0x6a3d1b)]);
    let b = s(t, 1.0);
    for x in [52.0, 98.0] {
        cv.rrect(x - 11.0, 150.0, 22.0, 37.0, 9.0, fur(x, 160.0, 22.0));
        cv.path(&format!("M{} 176 h22 v6 q0 6 -6 6 h-10 q-6 0 -6 -6 Z", x - 11.0), rgb(0x3b2314));
        cv.line(&format!("M{x} 180 v7"), rgb(0x1f120a), 1.6);
    }
    cv.path("M75 104 C108 104 114 140 108 166 Q75 180 42 166 C36 140 42 104 75 104 Z", fur(72.0, 130.0, 46.0));
    cv.ellipse(75.0, 148.0, 20.0, 22.0, rgb(0xe3c199));
    cv.rot(b * 2.6, 75.0, 110.0, |cv| {
        // Bois
        let antler = "M58 44 C52 28 44 24 34 20 M49 30 C46 22 47 14 50 8 M41 23 C34 24 28 22 22 16";
        cv.line(antler, rgb(0x5c3a1e), 7.0);
        cv.line(antler, rgb(0xa5794c), 4.0);
        cv.with(Transform::from_row(-1.0, 0.0, 0.0, 1.0, 150.0, 0.0), |cv| {
            cv.line(antler, rgb(0x5c3a1e), 7.0);
            cv.line(antler, rgb(0xa5794c), 4.0);
        });
        // Oreilles
        for m in [1.0f32, -1.0] {
            cv.with(Transform::from_row(m, 0.0, 0.0, 1.0, 75.0 - 75.0 * m, 0.0), |cv| {
                cv.rot(6.0 * s(t, 2.0).max(0.0), 46.0, 58.0, |cv| {
                    cv.path("M48 52 C34 44 22 48 17 56 C26 68 40 68 50 62 Z", rgb(0x7d4a24));
                    cv.path("M44 55 C35 50 28 52 24 57 C31 63 39 63 45 60 Z", rgb(0xe8a58c));
                });
            });
        }
        cv.path("M75 38 C104 38 108 64 104 84 C101 104 90 112 75 112 C60 112 49 104 46 84 C42 64 46 38 75 38 Z", fur(70.0, 64.0, 42.0));
        cv.ellipse(75.0, 95.0, 23.0, 17.0, rgb(0xe3c199));
        for x in [61.0, 89.0] {
            if blink(t) {
                cv.line(&format!("M{} 70 q5 4 10 0", x - 5.0), rgb(0x23150c), 2.6);
            } else {
                cv.ellipse(x, 69.0, 5.2, 6.6, rgb(0x23150c));
                cv.circle(x - 1.6, 66.4, 2.0, rgb(0xffffff));
                cv.circle(x + 1.6, 71.4, 1.0, rgba(0xffffff, 0.7));
            }
        }
        cv.line("M66 101 Q75 108 84 101", rgb(0x5c3418), 2.4);
        let g = 0.65 + 0.35 * s(t, 2.0);
        cv.glow(75.0, 88.0, 26.0, 0xff3b30, 0.65 * g);
        cv.circle(75.0, 88.0, 9.6, rad(72.0, 84.5, 13.0, &[(0.0, 0xff9d8f), (0.4, 0xf12f2f), (1.0, 0xa50f1a)]));
        cv.ellipse(72.0, 84.6, 2.7, 2.0, rgba(0xffffff, 0.85));
    });
    // Collier à grelots
    cv.path("M50 110 Q75 126 100 110 L101 119 Q75 135 49 119 Z", lin(49.0, 0.0, 101.0, 0.0, &[(0.0, 0x8f1220), (0.4, 0xd8303c), (1.0, 0x8f1220)]));
    for (x, y) in [(58.0, 122.0), (75.0, 128.0), (92.0, 122.0)] {
        cv.circle(x, y, 5.4, rad(x - 1.6, y - 1.8, 7.0, &[(0.0, 0xfff0b0), (0.5, 0xecb93c), (1.0, 0xa56f14)]));
        cv.line(&format!("M{} {} h5", x - 2.5, y + 1.6), rgb(0x6b430a), 1.2);
    }
}

fn lutin(cv: &mut Canvas, v: u8, t: f32) {
    let (c0, c1) = match v % 3 {
        0 => (0x3fae62, 0x1b6b38),
        1 => (0xe2434e, 0x941520),
        _ => (0x5a9be0, 0x27568f),
    };
    let (d0, d1) = if v % 3 == 1 { (0x3fae62, 0x1b6b38) } else { (0xe2434e, 0xa01824) };
    cv.shadow(60.0, 166.0, 36.0, 6.0);
    let b = s(t, 1.0);
    for (x, m) in [(48.0, -1.0f32), (72.0, 1.0)] {
        for i in 0..5 {
            cv.rect(x - 6.0, 124.0 + i as f32 * 6.4, 12.0, 6.5, rgb(if i % 2 == 0 { 0xfdf6ea } else { d0 }));
        }
        cv.with(Transform::from_row(m, 0.0, 0.0, 1.0, x, 0.0), |cv| {
            cv.path("M-8 154 L8 154 Q20 156 24 150 Q28 144 23 141 Q31 142 30 152 Q28 167 10 167 L-8 167 Z", rgb(c1));
            cv.circle(23.5, 141.0, 3.4, rgb(0xf0bb42));
        });
    }
    cv.path("M60 84 C80 84 88 108 90 130 l-8 6 -7 -6 -8 7 -7 -7 -8 7 -7 -7 -7 6 -8 -6 C32 108 40 84 60 84 Z", lin(32.0, 84.0, 90.0, 134.0, &[(0.0, c0), (1.0, c1)]));
    cv.path("M37 110 Q60 118 83 110 L84 118 Q60 126 36 118 Z", rgb(0x3a2414));
    cv.rrect(53.0, 111.0, 14.0, 12.0, 3.0, rgb(0xf0bb42));
    // Bras
    cv.line("M41 94 Q28 104 30 118", rgb(c1), 10.0);
    cv.circle(30.0, 122.0, 5.6, rgb(0xf7c9a4));
    cv.rot(14.0 * s(t, 2.0), 80.0, 96.0, |cv| {
        cv.line("M79 95 Q94 92 100 76", rgb(c0), 10.0);
        cv.circle(101.0, 71.0, 5.6, rgb(0xf7c9a4));
    });
    // Col
    cv.path("M40 88 L46 98 L53 90 L60 100 L67 90 L74 98 L80 88 Q60 80 40 88 Z", rgb(d0));
    cv.rot(b * 3.0, 60.0, 84.0, |cv| {
        for m in [1.0f32, -1.0] {
            cv.with(Transform::from_row(m, 0.0, 0.0, 1.0, 60.0 - 60.0 * m, 0.0), |cv| {
                cv.path("M38 62 L14 50 Q22 72 40 74 Z", rgb(0xf0b78e));
                cv.path("M37 65 L22 56 Q28 69 38 71 Z", rgb(0xe08f72));
            });
        }
        cv.ellipse(60.0, 64.0, 25.0, 23.0, rad(54.0, 58.0, 32.0, &[(0.0, 0xffe0c6), (1.0, 0xf2ba92)]));
        for x in [50.0, 70.0] {
            cv.ellipse(x + if x < 60.0 { -6.0 } else { 6.0 }, 72.0, 5.0, 3.6, rgba(0xf26d6d, 0.5));
            if blink(t) {
                cv.line(&format!("M{} 63 q4 3 8 0", x - 4.0), rgb(0x2c2320), 2.2);
            } else {
                cv.ellipse(x, 62.0, 3.6, 4.8, rgb(0x2c2320));
                cv.circle(x - 1.1, 60.2, 1.4, rgb(0xffffff));
            }
        }
        cv.circle(60.0, 69.0, 3.4, rgb(0xee9b7c));
        cv.path("M52 75 Q60 85 68 75 Q60 78 52 75 Z", rgb(0x9c3030));
        cv.path("M34 50 C38 26 48 12 66 4 C62 14 78 30 86 50 Q60 40 34 50 Z", lin(36.0, 10.0, 84.0, 50.0, &[(0.0, c0), (1.0, c1)]));
        cv.path("M32 48 Q60 36 88 48 L87 57 Q60 46 33 57 Z", rgb(d0));
        cv.circle(66.0, 4.5, 4.4, rad(64.5, 3.0, 6.0, &[(0.0, 0xfff0b0), (1.0, 0xc78d1f)]));
        cv.line("M34 53 l5 3 5 -5 5 3 5 -4 6 3 6 -3 5 4 5 -3 5 5 5 -3", rgba(d1, 0.8), 1.4);
    });
}

fn pingouin(cv: &mut Canvas, v: u8, t: f32) {
    let (c0, c1) = match v % 3 {
        0 => (0xe2434e, 0x941520),
        1 => (0x3fae62, 0x1b6b38),
        _ => (0xf0b03c, 0xa86f12),
    };
    cv.shadow(60.0, 141.0, 38.0, 6.0);
    for x in [44.0, 76.0] {
        cv.path(&format!("M{} 134 q-4 9 -9 9 q9 3 13 -1 q5 5 9 0 q6 2 10 -1 q-8 -1 -9 -8 Z", x - 5.0), rgb(0xf39a2c));
    }
    let b = s(t, 1.0);
    cv.rot(b * 3.0, 60.0, 140.0, |cv| {
        for m in [1.0f32, -1.0] {
            cv.with(Transform::from_row(m, 0.0, 0.0, 1.0, 60.0 - 60.0 * m, 0.0), |cv| {
                cv.rot(10.0 * (0.5 + 0.5 * s(t, 2.0)), 30.0, 78.0, |cv| {
                    cv.path("M33 72 C18 84 10 102 14 116 C24 112 32 102 36 92 Z", rgb(0x1c2a40));
                });
            });
        }
        cv.path("M60 30 C88 30 96 72 95 104 C94 128 80 139 60 139 C40 139 26 128 25 104 C24 72 32 30 60 30 Z", rad(48.0, 60.0, 84.0, &[(0.0, 0x3d5273), (0.6, 0x22324c), (1.0, 0x131d2f)]));
        cv.path("M60 78 C82 78 86 104 82 120 Q76 135 60 135 Q44 135 38 120 C34 104 38 78 60 78 Z", rad(54.0, 96.0, 48.0, &[(0.0, 0xffffff), (1.0, 0xd6e2ee)]));
        cv.path("M60 50 C66 42 82 42 83 58 C83 72 72 80 60 80 C48 80 37 72 37 58 C38 42 54 42 60 50 Z", rgb(0xf8fbfe));
        for x in [49.0, 71.0] {
            if blink(t) {
                cv.line(&format!("M{} 60 q4 3 8 0", x - 4.0), rgb(0x18202c), 2.3);
            } else {
                cv.ellipse(x, 59.0, 4.0, 5.0, rgb(0x18202c));
                cv.circle(x - 1.2, 57.2, 1.6, rgb(0xffffff));
            }
        }
        cv.ellipse(43.0, 68.0, 4.8, 3.2, rgba(0xff8f8f, 0.6));
        cv.ellipse(77.0, 68.0, 4.8, 3.2, rgba(0xff8f8f, 0.6));
        cv.path("M52 65 Q60 60 68 65 Q64 74 60 75 Q56 74 52 65 Z", lin(0.0, 62.0, 0.0, 75.0, &[(0.0, 0xffb84a), (1.0, 0xe07f16)]));
        cv.path("M32 80 Q60 94 88 80 L89 89 Q60 104 31 89 Z", lin(31.0, 0.0, 89.0, 0.0, &[(0.0, c1), (0.45, c0), (1.0, c1)]));
        cv.path("M40 90 L53 94 L50 118 L36 114 Z", rgb(c0));
        cv.line("M39 98 L51 102 M38 107 L50 110", rgb(0xfff3e0), 2.6);
        santa_hat(cv, 60.0, 40.0, 0.86, 2.0 * b);
    });
}

fn pain_epices(cv: &mut Canvas, t: f32) {
    cv.shadow(60.0, 141.0, 34.0, 6.0);
    cv.rot(3.0 * s(t, 1.0), 60.0, 140.0, |cv| {
        let limbs = "M60 86 L60 104 M60 108 L42 128 M60 108 L78 128";
        let arm = 6.0 * s(t, 2.0);
        for (w, hr, c) in [(33.0, 31.5, 0x7a431c), (28.0, 29.0, 0xc07a3c)] {
            cv.line(limbs, rgb(c), w);
            cv.line(&format!("M60 86 Q42 84 24 {}", 78.0 + arm), rgb(c), w * 0.86);
            cv.line(&format!("M60 86 Q78 84 96 {}", 78.0 - arm), rgb(c), w * 0.86);
            cv.circle(60.0, 44.0, hr, rgb(c));
        }
        cv.circle(60.0, 44.0, 28.0, rada(50.0, 34.0, 40.0, &[(0.0, 0xe8a862, 0.9), (1.0, 0xc07a3c, 0.0)]));
        for i in 0..14 {
            let a = i as f32 / 14.0 * TAU;
            cv.circle(60.0 + a.cos() * 23.5, 44.0 + a.sin() * 23.5, 2.1, rgb(0xfffaf0));
        }
        let ice = rgb(0xfffaf0);
        cv.line("M32 134 q4 -5 7 0 q4 5 7 0 q3 -4 6 0", ice.clone(), 2.8);
        cv.line("M68 134 q4 -5 7 0 q4 5 7 0 q3 -4 6 0", ice.clone(), 2.8);
        cv.line(&format!("M21 {} q5 4 0 8 q-5 4 0 8", 70.0 + arm), ice.clone(), 2.8);
        cv.line(&format!("M99 {} q-5 4 0 8 q5 4 0 8", 70.0 - arm), ice.clone(), 2.8);
        for x in [50.0, 70.0] {
            if blink(t) {
                cv.line(&format!("M{} 42 q4 3 8 0", x - 4.0), rgb(0x3a1d0a), 2.4);
            } else {
                cv.circle(x, 41.0, 4.0, rgb(0x3a1d0a));
                cv.circle(x - 1.2, 39.6, 1.3, rgb(0xffffff));
            }
        }
        cv.circle(43.0, 50.0, 4.0, rgba(0xf26d6d, 0.6));
        cv.circle(77.0, 50.0, 4.0, rgba(0xf26d6d, 0.6));
        cv.line("M49 53 Q60 64 71 53", ice, 3.0);
        for (y, c) in [(92.0, 0xd9222f), (106.0, 0x2a9455)] {
            cv.circle(60.0, y, 4.4, rad(58.6, y - 1.6, 6.0, &[(0.0, 0xffb0a8), (0.4, c), (1.0, c)]));
        }
        cv.path("M60 76 L46 69 L46 84 Z M60 76 L74 69 L74 84 Z", rgb(0xc81e2d));
        cv.circle(60.0, 76.5, 4.0, rgb(0x8f1220));
    });
}

fn candy(cv: &mut Canvas, d: &str, width: f32, c: u32, step: f32, b: [f32; 4]) {
    cv.line(d, rgba(0x5a0d16, 0.55), width + 3.0);
    if let Some(p) = thick(d, width) {
        cv.fill(&p, &rgb(0xfffdf8));
        cv.clip(&p, |cv| {
            let mut y = b[1] - (b[2] - b[0]);
            while y < b[3] + 10.0 {
                cv.path(&format!("M{} {} L{} {} l0 {} L{} {} Z", b[0], y + (b[2] - b[0]) * 0.6, b[2], y, step * 0.5, b[0], y + (b[2] - b[0]) * 0.6 + step * 0.5), rgb(c));
                y += step;
            }
        });
    }
}

fn sucre(cv: &mut Canvas, v: u8) {
    let c = [0xd4202e, 0x1f8a4c, 0xe06a9c][v as usize % 3];
    cv.shadow(30.0, 141.0, 24.0, 5.0);
    let d = "M28 132 L28 44 C28 6 66 6 64 44";
    candy(cv, d, 18.0, c, 20.0, [10.0, 6.0, 78.0, 146.0]);
    cv.line("M23.5 130 L23.5 44 C23.5 22 36 13 46 14", rgba(0xffffff, 0.55), 3.0);
    bow(cv, 28.0, 84.0, 0.72, if v % 3 == 1 { RED_BOW } else { [0x4cc27a, 0x1f7a47, 0x0f4d2b] });
}

fn boule_neige(cv: &mut Canvas, v: u8, t: f32, act: Option<f32>) {
    let (w0, w1) = [(0xb5303a, 0x6b0f1a), (0x2a7d50, 0x0f4329), (0x9a6a3c, 0x54341a)][v as usize % 3];
    cv.shadow(75.0, 161.0, 54.0, 7.0);
    let shake = act.map_or(0.0, |a| (a * 60.0).sin() * 7.0 * (1.0 - a).powi(2));
    cv.rot(shake, 75.0, 160.0, |cv| {
        cv.path("M28 128 L122 128 L130 160 Q75 170 20 160 Z", lin(20.0, 0.0, 130.0, 0.0, &[(0.0, w1), (0.4, w0), (1.0, w1)]));
        cv.path("M26 133 L124 133 L125 138 L25 138 Z M22 152 Q75 162 128 152 L129 156 Q75 166 21 156 Z", rgb(0xeab74a));
        cv.text(Font::Display, 15.0, 75.0, 151.0, Align::Center, "Joyeux Noël", rgb(0xffe9a8));
        let globe = ellipse(75.0, 68.0, 60.0, 60.0).unwrap();
        cv.fill(&globe, &lin(75.0, 8.0, 75.0, 128.0, &[(0.0, 0x0f2f5e), (0.55, 0x2f6ea6), (1.0, 0xa9d4ee)]));
        cv.clip(&globe, |cv| {
            for i in 0..14 {
                cv.circle(18.0 + hash(i) * 114.0, 12.0 + hash(i + 50) * 50.0, 0.9, rgba(0xffffff, 0.8));
            }
            cv.circle(104.0, 34.0, 9.0, rgb(0xfff4cf));
            cv.path("M6 112 Q50 84 96 104 Q120 94 144 108 L144 136 L6 136 Z", lin(0.0, 92.0, 0.0, 132.0, &[(0.0, 0xffffff), (1.0, 0xc3d8ec)]));
            // Chaumière
            cv.rect(80.0, 78.0, 32.0, 28.0, lin(80.0, 0.0, 112.0, 0.0, &[(0.0, 0xa1623a), (1.0, 0x74421f)]));
            cv.path("M73 81 L96 58 L119 81 Z", rgb(0xf4f9fd));
            cv.path("M78 82 L96 65 L114 82 Z", rgb(0x7d2a22));
            cv.glow(90.0, 92.0, 12.0, 0xffd76a, 0.7);
            cv.rect(86.0, 87.0, 8.0, 9.0, rgb(0xffe08a));
            cv.rect(99.0, 90.0, 8.0, 16.0, rgb(0x4a2612));
            // Sapins
            for (x, y, k) in [(46.0, 108.0, 1.0f32), (64.0, 104.0, 0.62), (28.0, 110.0, 0.6)] {
                cv.with(Transform::from_row(k, 0.0, 0.0, k, x, y), |cv| {
                    for (a, b, w) in [(-34.0, 0.0, 19.0), (-46.0, -18.0, 14.0), (-56.0, -34.0, 9.0)] {
                        cv.path(&tier(0.0, a, b, w, 3, 3.0), rgb(0x1f6e4a));
                        cv.path(&format!("M0 {a} L{} {} L{} {} Z", -w * 0.5, a + (b - a) * 0.55, w * 0.5, a + (b - a) * 0.55), rgba(0xffffff, 0.85));
                    }
                });
            }
            let n = if act.is_some() { 60 } else { 26 };
            let sp = if act.is_some() { 2.0 } else { 1.0 };
            for i in 0..n {
                let y = (hash(i + 200) + act.unwrap_or(t) * sp).fract();
                let x = 14.0 + hash(i + 300) * 122.0 + 5.0 * s(t + hash(i), 1.0);
                cv.circle(x, 6.0 + y * 116.0, 1.3 + hash(i + 400) * 1.3, rgba(0xffffff, 0.95));
            }
        });
        cv.circle(75.0, 68.0, 60.0, rada(75.0, 68.0, 60.0, &[(0.0, 0xffffff, 0.0), (0.82, 0xffffff, 0.02), (1.0, 0xffffff, 0.45)]));
        cv.path("M30 44 C36 28 50 18 62 16 C48 26 40 38 37 54 C34 56 29 52 30 44 Z", rgba(0xffffff, 0.55));
        cv.ellipse(112.0, 98.0, 4.0, 9.0, rgba(0xffffff, 0.25));
    });
}

fn maison(cv: &mut Canvas, t: f32) {
    cv.shadow(110.0, 201.0, 98.0, 8.0);
    // Cheminée et fumée
    for i in 0..4 {
        let p = (t + i as f32 / 4.0).fract();
        cv.circle(156.0 + 7.0 * s(p, 1.0) + p * 8.0, 34.0 - p * 28.0, 3.5 + p * 7.0, rgba(0xffffff, 0.5 * (1.0 - p)));
    }
    cv.rect(145.0, 40.0, 22.0, 42.0, lin(145.0, 0.0, 167.0, 0.0, &[(0.0, 0xb5672e), (1.0, 0x81431a)]));
    cv.path("M142 42 q2 -8 9 -7 q6 -4 11 0 q8 0 8 7 q-3 6 -7 1 q-5 7 -9 0 q-6 5 -12 -1 Z", rgb(0xfffaf2));
    cv.path("M40 100 L110 42 L180 100 L180 200 L40 200 Z", lin(40.0, 0.0, 180.0, 0.0, &[(0.0, 0xa65c28), (0.35, 0xc97f40), (1.0, 0x9a5222)]));
    // Porte
    cv.path("M92 200 L92 154 C92 134 128 134 128 154 L128 200 Z", rgb(0xfffaf2));
    cv.path("M97 200 L97 156 C97 140 123 140 123 156 L123 200 Z", lin(97.0, 0.0, 123.0, 0.0, &[(0.0, 0x7d3a1a), (1.0, 0x5a2610)]));
    cv.circle(117.0, 174.0, 2.6, rgb(0xf0bb42));
    cv.with(Transform::from_row(0.34, 0.0, 0.0, 0.34, 110.0, 160.0), |cv| {
        cv.circle(0.0, 0.0, 22.0, rgb(0x2a9455));
        cv.circle(0.0, 0.0, 11.0, rgb(0x6b2f15));
        cv.circle(0.0, 18.0, 6.0, rgb(0xd8232f));
    });
    // Fenêtres
    let fl = 0.8 + 0.2 * s(t, 3.0) * s(t, 1.0);
    for x in [64.0, 156.0] {
        cv.glow(x, 142.0, 34.0, 0xffcf5a, 0.5 * fl);
        cv.rrect(x - 15.0, 126.0, 30.0, 32.0, 5.0, rgb(0xfffaf2));
        cv.rrect(x - 11.0, 130.0, 22.0, 24.0, 3.0, lin(0.0, 130.0, 0.0, 154.0, &[(0.0, 0xfff0a8), (1.0, 0xffbe4a)]));
        cv.line(&format!("M{x} 130 v24 M{} 142 h22", x - 11.0), rgb(0xfffaf2), 2.6);
        for i in 0..4 {
            cv.circle(x - 13.5 + i as f32 * 9.0, 163.0, 3.6, rgb([0xd8232f, 0x2a9455, 0xf0bb42, 0x3b8fd6][i]));
        }
    }
    // Toit glacé
    cv.path("M20 104 L110 24 L200 104 L186 118 L110 52 L34 118 Z", lin(20.0, 24.0, 200.0, 118.0, &[(0.0, 0xffffff), (0.6, 0xf4ede2), (1.0, 0xd9cfc0)]));
    let mut d = String::from("M24 110 ");
    for i in 0..5 {
        let x = 34.0 + i as f32 * 15.2;
        d += &format!("Q{} {} {} {} ", x - 2.0, 124.0 - i as f32 * 13.2 + 8.0, x + 13.0, 106.0 - i as f32 * 13.2);
    }
    cv.line(&d, rgb(0xfffdf8), 7.0);
    cv.with(Transform::from_row(-1.0, 0.0, 0.0, 1.0, 220.0, 0.0), |cv| cv.line(&d, rgb(0xf4ede2), 7.0));
    for i in 0..5 {
        let f = i as f32 / 5.0;
        let c = [0xd8232f, 0x2a9455, 0xf0bb42, 0x3b8fd6, 0xe06a9c];
        for (x, k) in [(38.0 + f * 72.0, i), (182.0 - f * 72.0, (i + 2) % 5)] {
            let y = 100.0 - f * 64.0;
            cv.circle(x, y, 5.6, rad(x - 1.8, y - 1.8, 8.0, &[(0.0, 0xffffff), (0.3, c[k]), (1.0, c[k])]));
        }
    }
    cv.circle(110.0, 32.0, 8.6, rad(107.0, 29.0, 12.0, &[(0.0, 0xffb0a8), (0.5, 0xd8232f), (1.0, 0x8f1220)]));
    for x in [42.0, 178.0] {
        candy(cv, &format!("M{x} 122 L{x} 194"), 8.0, 0xd4202e, 12.0, [x - 6.0, 116.0, x + 6.0, 200.0]);
    }
    cv.path("M12 202 Q28 188 52 195 Q80 187 110 195 Q142 187 168 195 Q194 188 208 202 Z", lin(0.0, 187.0, 0.0, 203.0, &[(0.0, 0xffffff), (1.0, 0xc9dcef)]));
}

fn flame(cv: &mut Canvas, x: f32, y: f32, w: f32, h: f32, t: f32, ph: f32, c: Fill) {
    let k = 1.0 + 0.16 * s(t + ph, 3.0) + 0.08 * s(t + ph * 2.0, 5.0);
    let lean = w * 0.32 * s(t + ph, 2.0);
    let h = h * k;
    cv.path(&format!(
        "M{x} {y} C{} {y} {} {} {} {} C{} {} {} {y} {x} {y} Z",
        x - w, x - w * 0.8, y - h * 0.45, x + lean, y - h,
        x + w * 0.9, y - h * 0.4, x + w
    ), c);
}

fn cheminee(cv: &mut Canvas, t: f32) {
    cv.shadow(115.0, 211.0, 108.0, 8.0);
    cv.rect(24.0, 60.0, 182.0, 150.0, lin(24.0, 0.0, 206.0, 0.0, &[(0.0, 0x8e4030), (0.5, 0xb4543f), (1.0, 0x823828)]));
    for r in 0..11 {
        let y = 62.0 + r as f32 * 13.6;
        for c in 0..9 {
            let x = 26.0 + c as f32 * 22.0 - if r % 2 == 0 { 0.0 } else { 11.0 };
            let (a, b) = (x.max(26.0), (x + 20.0).min(204.0));
            if b > a + 2.0 {
                let h = hash(r * 31 + c);
                cv.rrect(a, y, b - a, 11.6, 1.8, rgba(if h > 0.6 { 0xd27860 } else if h > 0.3 { 0xa64a37 } else { 0x7a3224 }, 0.6));
            }
        }
    }
    cv.rrect(8.0, 200.0, 214.0, 12.0, 3.0, lin(0.0, 200.0, 0.0, 212.0, &[(0.0, 0xb9a898), (1.0, 0x7d6e62)]));
    // Foyer
    let fire = svg("M66 200 L66 136 C66 104 164 104 164 136 L164 200 Z").unwrap();
    cv.fill(&fire, &lin(0.0, 108.0, 0.0, 200.0, &[(0.0, 0x140a08), (1.0, 0x3a160c)]));
    cv.clip(&fire, |cv| {
        let g = 0.8 + 0.2 * s(t, 3.0);
        cv.glow(115.0, 190.0, 76.0, 0xff7a1e, 0.8 * g);
        for (x, w, h, p) in [(92.0, 15.0, 50.0, 0.1), (115.0, 20.0, 70.0, 0.45), (139.0, 15.0, 54.0, 0.8)] {
            flame(cv, x, 194.0, w, h, t, p, lin(0.0, 194.0, 0.0, 194.0 - h, &[(0.0, 0xff5a1a), (1.0, 0xffa62b)]));
        }
        for (x, w, h, p) in [(98.0, 9.0, 34.0, 0.3), (117.0, 12.0, 46.0, 0.6), (134.0, 9.0, 34.0, 0.9)] {
            flame(cv, x, 194.0, w, h, t, p, lin(0.0, 194.0, 0.0, 194.0 - h, &[(0.0, 0xffb52e), (1.0, 0xffef9c)]));
        }
        for i in 0..7 {
            let p = (t + hash(i)).fract();
            cv.circle(88.0 + hash(i + 9) * 56.0 + 4.0 * s(p, 1.0), 184.0 - p * 64.0, 1.5, rgba(0xffd76a, 1.0 - p));
        }
        for (d, c) in [("M82 194 L146 188", 0x5c3519), ("M84 187 L148 195", 0x74451f)] {
            cv.line(d, rgb(0x2d180a), 13.0);
            cv.line(d, rgb(c), 10.0);
        }
        cv.circle(147.0, 188.0, 4.4, rgb(0xd19a5a));
        cv.circle(83.0, 187.0, 4.4, rgb(0xd19a5a));
    });
    cv.line("M66 200 L66 136 C66 104 164 104 164 136 L164 200", rgb(0xd9c8b6), 5.0);
    // Manteau
    cv.rrect(10.0, 44.0, 210.0, 18.0, 4.0, lin(0.0, 44.0, 0.0, 62.0, &[(0.0, 0x94602f), (1.0, 0x5a3517)]));
    cv.rrect(10.0, 44.0, 210.0, 5.0, 2.5, rgba(0xffffff, 0.2));
    cv.line("M14 63 Q48 84 82 66 Q115 88 148 66 Q182 84 216 63", rgb(0x14552f), 9.0);
    cv.line("M14 61 Q48 82 82 64 Q115 86 148 64 Q182 82 216 61", rgb(0x2a8f52), 5.6);
    for i in 0..11 {
        let u = i as f32 / 10.0;
        let y = 65.0 + 13.0 * (u * std::f32::consts::PI * 3.0).sin().abs();
        let on = 0.55 + 0.45 * s(t + i as f32 * 0.31, 1.0);
        let c = LIGHTS[i % 5];
        cv.glow(18.0 + u * 194.0, y, 10.0, c, 0.7 * on);
        cv.circle(18.0 + u * 194.0, y, 2.8, rgb(c));
    }
    for (x, v) in [(48.0, 0u8), (182.0, 1)] {
        cv.with(Transform::from_row(0.42, 0.0, 0.0, 0.42, x - 24.0, 72.0), |cv| chaussette(cv, v, 0.0));
    }
    // Bougies sur le manteau
    for (x, h) in [(34.0, 20.0), (48.0, 13.0), (196.0, 18.0)] {
        cv.rrect(x - 4.5, 44.0 - h, 9.0, h, 2.0, lin(x - 4.0, 0.0, x + 4.0, 0.0, &[(0.0, 0xffffff), (1.0, 0xe2d4c0)]));
        cv.glow(x, 38.0 - h, 14.0, 0xffc85a, 0.6);
        flame(cv, x, 44.0 - h, 3.2, 10.0, t, x, rgb(0xffcf4a));
    }
    cv.with(Transform::from_row(0.3, 0.0, 0.0, 0.3, 142.0, 6.0), |cv| cadeau(cv, 1, 0.0, None));
    cv.with(Transform::from_row(0.17, 0.0, 0.0, 0.17, 98.0, 0.0), |cv| sapin(cv, 0, t, None));
}

fn lanterne(cv: &mut Canvas, v: u8, t: f32) {
    let (m0, m1) = [(0x4a5262, 0x1c212b), (0xc7333f, 0x74101c), (0xe0ad4a, 0x8a5c14)][v as usize % 3];
    cv.shadow(50.0, 161.0, 40.0, 6.0);
    cv.line("M34 34 C30 6 70 6 66 34", rgb(m1), 4.0);
    cv.path("M50 20 L78 48 L22 48 Z", lin(22.0, 20.0, 78.0, 48.0, &[(0.0, m0), (1.0, m1)]));
    cv.circle(50.0, 20.0, 5.0, rgb(m0));
    cv.rrect(18.0, 46.0, 64.0, 8.0, 3.0, rgb(m1));
    let g = 0.85 + 0.15 * s(t, 3.0) + 0.05 * s(t, 7.0);
    cv.rect(24.0, 54.0, 52.0, 92.0, lina(0.0, 54.0, 0.0, 146.0, &[(0.0, 0xffe9b0, 0.35), (1.0, 0xffb84a, 0.6)]));
    cv.glow(50.0, 98.0, 52.0, 0xffb347, 0.75 * g);
    cv.rrect(39.0, 108.0, 22.0, 38.0, 3.0, lin(39.0, 0.0, 61.0, 0.0, &[(0.0, 0xfff8ea), (1.0, 0xe6d3b4)]));
    cv.path("M39 112 q3 12 6 2 q4 10 7 0 q4 6 9 -2 l0 -4 l-22 0 Z", rgb(0xffffff));
    cv.line("M50 108 v-6", rgb(0x3a2a1a), 1.8);
    flame(cv, 50.0, 106.0, 8.0, 28.0, t, 0.2, lin(0.0, 106.0, 0.0, 78.0, &[(0.0, 0xff8a24), (1.0, 0xffd24a)]));
    flame(cv, 50.0, 105.0, 4.0, 15.0, t, 0.5, rgb(0xfff6c9));
    for x in [22.0, 47.5, 73.0] {
        cv.rect(x, 52.0, 5.0, 96.0, if x == 47.5 { rgba(m1, 0.35) } else { rgb(m1) });
    }
    cv.path("M28 56 L40 56 L30 120 L28 120 Z", rgba(0xffffff, 0.22));
    cv.rrect(16.0, 146.0, 68.0, 8.0, 3.0, rgb(m0));
    cv.rrect(12.0, 153.0, 76.0, 9.0, 3.0, rgb(m1));
    cv.path("M20 47 q6 -8 14 -5 q8 -8 16 -2 q9 -6 16 1 q9 -2 14 6 q-8 6 -14 1 q-8 7 -16 0 q-9 6 -15 0 q-9 5 -15 -1 Z", rgb(0xffffff));
    holly(cv, 50.0, 150.0, 1.05);
}

fn chocolat(cv: &mut Canvas, v: u8, t: f32) {
    let (c0, c1) = [(0xdd3a46, 0x8c1420), (0x35995f, 0x145233), (0x4b83c4, 0x234c80)][v as usize % 3];
    cv.shadow(58.0, 141.0, 48.0, 6.0);
    for i in 0..3 {
        let p = (t + i as f32 / 3.0).fract();
        let x = 40.0 + i as f32 * 17.0;
        let y = 42.0 - p * 30.0;
        cv.line(&format!("M{x} {y} q6 -5 0 -10 q-6 -5 0 -10", ), rgba(0xffffff, 0.55 * (p * std::f32::consts::PI).sin()), 4.0);
    }
    cv.line("M94 76 C124 70 124 116 90 116", rgb(c1), 13.0);
    cv.line("M94 76 C120 72 120 112 90 114", rgb(c0), 8.0);
    // Sucre d'orge qui dépasse
    cv.rot(16.0, 84.0, 60.0, |cv| {
        candy(cv, "M80 72 L80 34 C80 18 98 18 97 34", 7.0, 0xd4202e, 10.0, [72.0, 14.0, 104.0, 80.0]);
    });
    cv.path("M16 58 L100 58 L95 128 Q92 142 78 142 L38 142 Q24 142 21 128 Z", lin(16.0, 0.0, 100.0, 0.0, &[(0.0, c1), (0.32, c0), (1.0, c1)]));
    cv.ellipse(58.0, 58.0, 42.0, 9.0, rgb(0xfff8ee));
    cv.ellipse(58.0, 59.0, 38.0, 7.0, rgb(0x5a3018));
    // Chantilly et guimauves
    for (x, y, r) in [(36.0, 54.0, 12.0), (58.0, 50.0, 15.0), (78.0, 55.0, 11.0), (47.0, 46.0, 10.0), (67.0, 45.0, 10.0)] {
        cv.circle(x, y, r, rad(x - r * 0.3, y - r * 0.4, r * 1.5, &[(0.0, 0xffffff), (0.7, 0xf6efe6), (1.0, 0xd9cbbb)]));
    }
    for (x, y, a) in [(44.0, 42.0, -14.0), (62.0, 36.0, 12.0)] {
        cv.rot(a, x, y, |cv| {
            cv.rrect(x - 7.0, y - 6.0, 14.0, 12.0, 4.0, lin(x - 7.0, 0.0, x + 7.0, 0.0, &[(0.0, 0xffffff), (1.0, 0xffd9de)]));
        });
    }
    for i in 0..9 {
        cv.circle(34.0 + hash(i) * 46.0, 40.0 + hash(i + 20) * 16.0, 1.2, rgb(0x6b3a1c));
    }
    cv.flake(58.0, 102.0, 21.0, 0.0, rgba(0xffffff, 0.92), 3.2);
    cv.path("M24 66 L33 66 L36 128 L30 130 Z", rgba(0xffffff, 0.18));
}

fn casse_noisette(cv: &mut Canvas, v: u8, t: f32) {
    let (c0, c1) = [(0xd8303c, 0x8f1220), (0x2f6fc0, 0x173f74), (0x2f955a, 0x145233)][v as usize % 3];
    let gold = |x: f32, y: f32| rad(x - 1.5, y - 1.5, 6.0, &[(0.0, 0xfff0b0), (0.6, 0xecb93c), (1.0, 0xa56f14)]);
    cv.shadow(50.0, 201.0, 38.0, 6.0);
    cv.rrect(16.0, 192.0, 68.0, 11.0, 3.0, lin(0.0, 192.0, 0.0, 203.0, &[(0.0, 0x3f9a62), (1.0, 0x1b5a34)]));
    for x in [38.0, 62.0] {
        cv.rect(x - 9.0, 142.0, 18.0, 28.0, lin(x - 9.0, 0.0, x + 9.0, 0.0, &[(0.0, 0xffffff), (1.0, 0xcfd8e2)]));
        cv.path(&format!("M{} 164 h20 v24 q0 5 -5 5 h-10 q-5 0 -5 -5 Z", x - 10.0), lin(x - 10.0, 0.0, x + 10.0, 0.0, &[(0.0, 0x3a4150), (1.0, 0x171b24)]));
    }
    cv.path("M24 92 L76 92 L79 150 L21 150 Z", lin(21.0, 0.0, 79.0, 0.0, &[(0.0, c1), (0.4, c0), (1.0, c1)]));
    cv.rect(21.0, 130.0, 58.0, 8.0, rgb(0x20242e));
    cv.rrect(43.0, 128.0, 14.0, 12.0, 2.0, rgb(0xecb93c));
    for y in [100.0, 110.0, 120.0] {
        cv.line(&format!("M36 {y} h28"), rgb(0xecb93c), 2.4);
        cv.circle(36.0, y, 2.8, gold(36.0, y));
        cv.circle(64.0, y, 2.8, gold(64.0, y));
    }
    let a = 4.0 * s(t, 1.0);
    for (x, m) in [(18.0, 1.0f32), (82.0, -1.0)] {
        cv.rot(a * m, x, 98.0, |cv| {
            cv.rrect(x - 7.0, 94.0, 14.0, 42.0, 7.0, lin(x - 7.0, 0.0, x + 7.0, 0.0, &[(0.0, c0), (1.0, c1)]));
            cv.rect(x - 7.0, 126.0, 14.0, 4.0, rgb(0xecb93c));
            cv.circle(x, 139.0, 6.0, rgb(0xf5c8a2));
        });
        cv.ellipse(x, 95.0, 11.0, 6.0, rgb(0xecb93c));
        cv.line(&format!("M{} 98 v6 M{} 99 v6 M{x} 100 v6 M{} 99 v6 M{} 98 v6", x - 8.0, x - 4.0, x + 4.0, x + 8.0), rgb(0xd19a2a), 1.8);
    }
    // Tête
    cv.rrect(27.0, 46.0, 46.0, 48.0, 10.0, lin(27.0, 0.0, 73.0, 0.0, &[(0.0, 0xf0b98e), (0.4, 0xffdcc0), (1.0, 0xe6aa80)]));
    cv.path("M25 52 Q20 74 27 86 L32 70 L31 50 Z M75 52 Q80 74 73 86 L68 70 L69 50 Z", rgb(0xf6fafe));
    for x in [40.0, 60.0] {
        cv.circle(x, 60.0, 5.0, rgb(0xffffff));
        if blink(t) {
            cv.line(&format!("M{} 60 h8", x - 4.0), rgb(0x20242e), 2.2);
        } else {
            cv.circle(x, 60.0, 2.7, rgb(0x20242e));
        }
        cv.circle(x + if x < 50.0 { -5.0 } else { 5.0 }, 70.0, 4.2, rgba(0xf26d6d, 0.6));
    }
    cv.line("M35 52 q5 -3 10 0 M55 52 q5 -3 10 0", rgb(0x20242e), 2.4);
    cv.path("M47 62 L53 62 L54 71 Q50 74 46 71 Z", rgb(0xeeb089));
    cv.path("M50 73 Q40 68 32 77 Q42 80 50 76 Q58 80 68 77 Q60 68 50 73 Z", rgb(0x20242e));
    // Mâchoire qui claque
    let j = (s(t, 4.0).max(0.0) * 4.0) * if t < 0.5 { 1.0 } else { 0.0 };
    cv.rect(41.0, 78.0, 18.0, 5.0 + j, rgb(0x7a1c1c));
    cv.rect(41.0, 78.0, 18.0, 4.0, rgb(0xffffff));
    cv.line("M45.5 78 v4 M50 78 v4 M54.5 78 v4", rgb(0xb9c2cc), 0.9);
    cv.path(&format!("M39 {0} h22 v8 q-3 14 -11 15 q-8 -1 -11 -15 Z", 83.0 + j), rgb(0xf6fafe));
    // Shako
    cv.path("M26 48 L23 10 Q50 0 77 10 L74 48 Q50 40 26 48 Z", lin(23.0, 0.0, 77.0, 0.0, &[(0.0, 0x171b24), (0.35, 0x3d4657), (1.0, 0x12151c)]));
    cv.path("M25 42 Q50 34 75 42 L74 50 Q50 42 26 50 Z", rgb(0xecb93c));
    cv.path("M23 10 Q50 0 77 10 L76 16 Q50 6 24 16 Z", rgb(0xecb93c));
    cv.star(50.0, 26.0, 9.0, 4.0, 5, 0.0, rgb(0xffd658));
}

fn couronne(cv: &mut Canvas, t: f32) {
    let (cx, cy) = (90.0, 98.0);
    cv.line("M90 24 L90 2", rgb(0xc81e2d), 7.0);
    for (ring, n, r, len, cols) in [
        (0u32, 30, 74.0f32, 26.0f32, [0x0f4a2c, 0x155a37]),
        (1, 28, 46.0, 24.0, [0x145434, 0x1a6a40]),
        (2, 32, 61.0, 27.0, [0x1f7a47, 0x2a9455]),
        (3, 24, 60.0, 21.0, [0x37a866, 0x2a9455]),
    ] {
        for i in 0..n {
            let h = hash(ring * 100 + i as u32);
            let a = (i as f32 + h * 0.6) / n as f32 * TAU;
            let rr = r + (h - 0.5) * 9.0;
            let (x, y) = (cx + a.cos() * rr, cy + a.sin() * rr);
            let dir = a.to_degrees() + 90.0 + (hash(ring * 77 + i as u32) - 0.5) * 95.0;
            cv.rot(dir, x, y, |cv| {
                cv.path(&format!("M{} {y} Q{x} {} {} {y} Q{x} {} {} {y} Z", x - len / 2.0, y - 8.0, x + len / 2.0, y + 8.0, x - len / 2.0), rgb(cols[(h * 9.7) as usize % 2]));
                cv.line(&format!("M{} {y} L{} {y}", x - len * 0.35, x + len * 0.35), rgba(0x7fd6a0, 0.35), 1.0);
            });
        }
    }
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU + 0.35;
        if (a - TAU * 0.25).abs() < 0.3 {
            continue;
        }
        let (x, y) = (cx + a.cos() * 60.0, cy + a.sin() * 60.0);
        for (dx, dy) in [(-4.5, 2.0), (4.5, 1.0), (0.0, -5.0)] {
            cv.circle(x + dx, y + dy, 5.4, rad(x + dx - 1.6, y + dy - 1.8, 7.0, &[(0.0, 0xff8a80), (0.5, 0xd8232f), (1.0, 0x8f1220)]));
        }
    }
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + 0.1;
        let r = if i % 2 == 0 { 72.0 } else { 48.0 };
        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
        let on = 0.5 + 0.5 * s(t + i as f32 * 0.41, 1.0);
        cv.glow(x, y, 13.0, 0xffd970, 0.85 * on);
        cv.circle(x, y, 2.7, rgb(0xfff2c0));
    }
    bow(cv, cx, 148.0, 1.28, RED_BOW);
}

fn chaussette(cv: &mut Canvas, v: u8, t: f32) {
    let ([c0, c1], [p0, p1]) = match v % 3 {
        0 => ([0xe2434e, 0x941520], [0x37a866, 0x1b6b3c]),
        1 => ([0x35a061, 0x145233], [0xe2434e, 0x941520]),
        _ => ([0x4b8fdd, 0x204c86], [0xfdf3e0, 0xc9b78f]),
    };
    cv.rot(2.4 * s(t, 1.0), 34.0, 4.0, |cv| {
        cv.line("M30 26 C20 4 44 0 40 24", rgb(c1), 4.0);
        // Friandises qui dépassent
        cv.rot(-10.0, 44.0, 30.0, |cv| candy(cv, "M44 40 L44 18 C44 6 58 6 57 18", 6.0, 0xd4202e, 9.0, [36.0, 2.0, 64.0, 44.0]));
        cv.with(Transform::from_row(0.62, 0.0, 0.0, 0.62, 72.0, 26.0), |cv| teddy(cv));
        cv.path("M26 40 L84 40 L84 92 C84 108 104 112 104 132 C104 150 84 156 66 150 L38 138 C26 132 26 120 26 108 Z",
            lin(26.0, 40.0, 100.0, 150.0, &[(0.0, c0), (1.0, c1)]));
        cv.path("M80 108 C98 112 104 120 104 132 C104 146 92 153 78 152 C74 138 74 122 80 108 Z", lin(74.0, 110.0, 104.0, 150.0, &[(0.0, p0), (1.0, p1)]));
        cv.path("M26 104 C40 104 48 118 42 140 L38 138 C26 132 26 120 26 104 Z", rgb(p1));
        cv.line("M80 110 q-7 20 -2 40", rgba(0xffffff, 0.6), 1.6);
        cv.flake(56.0, 84.0, 14.0, 0.0, rgba(0xffffff, 0.9), 2.2);
        cv.rrect(19.0, 30.0, 72.0, 22.0, 9.0, lin(0.0, 30.0, 0.0, 52.0, &[(0.0, 0xffffff), (1.0, 0xd3dfea)]));
        for i in 0..8 {
            cv.circle(27.0 + i as f32 * 8.2, 41.0 + (i % 2) as f32 * 4.0 - 2.0, 1.8, rgba(0xb8cadb, 0.6));
        }
    });
}

fn cloches(cv: &mut Canvas, t: f32, act: Option<f32>) {
    let amp = act.map_or(5.0, |a| 5.0 + 22.0 * (1.0 - a));
    let ph = act.map_or(t, |a| a * 4.0);
    let bell = |cv: &mut Canvas, x: f32, base: f32, off: f32| {
        cv.rot(base + amp * s(ph + off, 1.0), x, 38.0, |cv| {
            cv.at(x, 38.0, |cv| {
                let sw = -3.0 * s(ph + off, 1.0);
                cv.circle(sw, 78.0, 7.0, rad(sw - 2.0, 75.0, 9.0, &[(0.0, 0xd89a2a), (1.0, 0x7a4c0a)]));
                cv.path("M0 6 C22 6 26 28 28 48 C29 58 34 62 38 68 L-38 68 C-34 62 -29 58 -28 48 C-26 28 -22 6 0 6 Z",
                    lin(-38.0, 0.0, 38.0, 0.0, &[(0.0, 0xa86c10), (0.3, 0xffe28a), (0.55, 0xf0b53a), (1.0, 0x94590a)]));
                cv.path("M-29 48 C-30 58 -34 62 -38 68 L38 68 C34 62 30 58 29 48 Q0 56 -29 48 Z", rgba(0x7a4a08, 0.28));
                cv.ellipse(0.0, 68.0, 38.0, 6.0, lin(-38.0, 0.0, 38.0, 0.0, &[(0.0, 0x8a560c), (0.35, 0xf7cf66), (1.0, 0x7a4a08)]));
                cv.path("M-14 14 C-20 24 -21 38 -22 48 L-15 50 C-15 36 -14 24 -8 14 Z", rgba(0xffffff, 0.5));
            });
        });
    };
    bell(cv, 88.0, -20.0, 0.12);
    bell(cv, 62.0, 18.0, 0.0);
    bow(cv, 75.0, 34.0, 1.3, RED_BOW);
    holly(cv, 75.0, 33.0, 0.95);
}

fn boule_noel(cv: &mut Canvas, v: u8, t: f32) {
    let c: [u32; 3] = [
        [0xff8278, 0xcf1f2d, 0x74101c],
        [0x7fe0a4, 0x1f8a4c, 0x0c4526],
        [0x9ad8ff, 0x2a78bf, 0x123c66],
        [0xfff2bc, 0xe5ae38, 0x8a5a10],
        [0xe0b0ff, 0x8a45bd, 0x451c69],
    ][v as usize % 5];
    cv.rot(4.0 * s(t, 1.0), 45.0, 2.0, |cv| {
        cv.line("M45 2 L45 58", rgb(0xe9c35a), 1.8);
        cv.rrect(37.0, 56.0, 16.0, 13.0, 3.0, lin(37.0, 0.0, 53.0, 0.0, &[(0.0, 0xa06b14), (0.4, 0xffe9a0), (1.0, 0x9a6512)]));
        cv.line("M45 58 C38 48 52 48 45 58", rgb(0xd19a2a), 2.4);
        let b = ellipse(45.0, 106.0, 40.0, 40.0).unwrap();
        cv.fill(&b, &rad(32.0, 92.0, 60.0, &[(0.0, c[0]), (0.42, c[1]), (1.0, c[2])]));
        cv.clip(&b, |cv| {
            cv.path("M0 96 Q45 112 90 96 L90 118 Q45 134 0 118 Z", rgba(0xfffaf0, 0.9));
            for i in 0..4 {
                let x = 12.0 + i as f32 * 22.0;
                let y = 113.0 - ((x - 45.0) / 45.0).powi(2) * 6.0;
                cv.flake(x, y, 8.4, 0.0, rgb(c[1]), 1.6);
            }
            cv.line("M0 92 Q45 108 90 92 M0 122 Q45 138 90 122", rgb(0xffe08a), 2.2);
            cv.circle(45.0, 106.0, 40.0, rada(45.0, 106.0, 40.0, &[(0.0, 0x000000, 0.0), (0.75, 0x000000, 0.0), (1.0, 0x1a0510, 0.45)]));
        });
        cv.path("M20 92 C24 80 34 74 42 73 C32 80 27 88 26 98 C24 100 19 98 20 92 Z", rgba(0xffffff, 0.7));
        cv.circle(66.0, 130.0, 3.0, rgba(0xffffff, 0.3));
    });
}

fn compte(cv: &mut Canvas, t: f32, cd: &Countdown) {
    cv.shadow(95.0, 181.0, 60.0, 7.0);
    for x in [48.0, 142.0] {
        cv.rect(x - 6.0, 96.0, 12.0, 86.0, lin(x - 6.0, 0.0, x + 6.0, 0.0, &[(0.0, 0x5a3517), (0.5, 0x8f5c30), (1.0, 0x4a2a11)]));
    }
    cv.rrect(10.0, 34.0, 170.0, 98.0, 7.0, lin(0.0, 34.0, 0.0, 132.0, &[(0.0, 0xa56c3a), (1.0, 0x6f431f)]));
    for (i, y) in [36.0, 68.0, 100.0].into_iter().enumerate() {
        cv.rrect(12.0, y, 166.0, 30.0, 4.0, lin(12.0, 0.0, 178.0, 0.0, &[(0.0, 0x9a6233), (0.4, 0xbb8049), (1.0, 0x8b5629)]));
        for j in 0..3 {
            let h = hash(i as u32 * 7 + j);
            cv.line(&format!("M{} {} q30 {} 60 0", 18.0 + h * 80.0, y + 7.0 + j as f32 * 8.0, h * 4.0 - 2.0), rgba(0x6b3f1a, 0.4), 1.2);
        }
    }
    for (x, y) in [(19.0, 44.0), (171.0, 44.0), (19.0, 122.0), (171.0, 122.0)] {
        cv.circle(x, y, 2.6, rgb(0x4a2a11));
        cv.circle(x - 0.7, y - 0.7, 0.9, rgba(0xffffff, 0.6));
    }
    let size = if cd.big.len() > 5 { 37.0 } else { 50.0 };
    cv.text(Font::Display, size, 96.5, 92.5, Align::Center, &cd.big, rgba(0x3a1d0a, 0.65));
    cv.text(Font::Display, size, 95.0, 91.0, Align::Center, &cd.big, rgb(0xfff6e2));
    cv.text(Font::Display, 21.0, 95.8, 118.8, Align::Center, &cd.small, rgba(0x3a1d0a, 0.65));
    cv.text(Font::Display, 21.0, 95.0, 118.0, Align::Center, &cd.small, rgb(0xffe08a));
    // Neige et lumières sur le panneau
    cv.path("M6 40 Q8 24 26 28 Q40 17 58 26 Q76 15 95 25 Q116 14 134 26 Q152 18 166 28 Q184 25 184 40 q-6 8 -14 1 q-9 9 -18 0 q-8 7 -17 0 q-9 11 -20 0 q-10 7 -20 0 q-9 10 -19 0 q-10 6 -19 -1 q-9 9 -19 1 q-11 7 -18 -1 q-8 7 -14 0 Z",
        lin(0.0, 16.0, 0.0, 48.0, &[(0.0, 0xffffff), (1.0, 0xc9dcef)]));
    for i in 0..9 {
        let x = 20.0 + i as f32 * 18.8;
        let y = 134.0 + 5.0 * (i as f32 * 1.57).sin().abs();
        let on = 0.5 + 0.5 * s(t + i as f32 * 0.29, 1.0);
        cv.glow(x, y, 11.0, LIGHTS[i % 5], 0.8 * on);
        cv.circle(x, y, 3.0, rgb(LIGHTS[i % 5]));
        cv.circle(x, y, 1.4, rgba(0xffffff, 0.4 + 0.5 * on));
    }
    holly(cv, 166.0, 40.0, 1.0);
    cv.path("M28 183 Q42 172 58 178 Q80 170 98 178 Q122 170 140 178 Q154 173 164 183 Z", lin(0.0, 171.0, 0.0, 184.0, &[(0.0, 0xffffff), (1.0, 0xc9dcef)]));
}
