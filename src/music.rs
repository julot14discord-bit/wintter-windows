//! Boîte à musique : chants de Noël traditionnels (domaine public)
//! synthétisés à la volée, et petits bruitages.

use crate::gfx::Rng;
use std::f32::consts::TAU;

pub const RATE: u32 = 32_000;

pub struct Song {
    pub title: &'static str,
    /// Noires par minute.
    pub bpm: f32,
    /// Temps par mesure.
    pub beats: f32,
    /// Durée de l'anacrouse, en noires.
    pub pickup: f32,
    /// Notes « Do4:1.5 » en notation anglaise ; `-` pour un silence.
    pub notes: &'static str,
    /// Un accord par mesure (ou deux séparés par `/`).
    pub chords: &'static str,
    /// Grelots sur chaque temps.
    pub bells: bool,
}

pub const SONGS: [Song; 7] = [
    Song {
        title: "Vive le vent",
        bpm: 176.0,
        beats: 4.0,
        pickup: 0.0,
        notes: "G4 E5 D5 C5 G4:3 G4:.5 G4:.5 G4 E5 D5 C5 A4:4 A4 F5 E5 D5 B4:4 G5 G5 F5 D5 E5:4 \
                G4 E5 D5 C5 G4:4 G4 E5 D5 C5 A4:3 A4 A4 F5 E5 D5 G5 G5 G5 G5 A5 G5 F5 D5 C5:2 G5:2 \
                E5 E5 E5:2 E5 E5 E5:2 E5 G5 C5:1.5 D5:.5 E5:4 F5 F5 F5:1.5 F5:.5 F5 E5 E5 E5:.5 E5:.5 E5 D5 D5 E5 D5:2 G5:2 \
                E5 E5 E5:2 E5 E5 E5:2 E5 G5 C5:1.5 D5:.5 E5:4 F5 F5 F5:1.5 F5:.5 F5 E5 E5 E5:.5 E5:.5 G5 G5 F5 D5 C5:4",
        chords: "C C C F F G G C C C C F F G G C C C C C F C D G C C C C F C G C",
        bells: true,
    },
    Song {
        title: "Douce nuit",
        bpm: 84.0,
        beats: 3.0,
        pickup: 0.0,
        notes: "G4:1.5 A4:.5 G4 E4:3 G4:1.5 A4:.5 G4 E4:3 D5:2 D5 B4:3 C5:2 C5 G4:3 \
                A4:2 A4 C5:1.5 B4:.5 A4 G4:1.5 A4:.5 G4 E4:3 A4:2 A4 C5:1.5 B4:.5 A4 G4:1.5 A4:.5 G4 E4:3 \
                D5:2 D5 F5:1.5 D5:.5 B4 C5:3 E5:3 C5 G4 E4 G4:1.5 F4:.5 D4 C4:3 -:3",
        chords: "C C C C G G C C F F C C F F C C G G C C C G C C",
        bells: false,
    },
    Song {
        title: "Joyeux Noël à tous (We Wish You)",
        bpm: 168.0,
        beats: 3.0,
        pickup: 1.0,
        notes: "G4 C5 C5:.5 D5:.5 C5:.5 B4:.5 A4 A4 A4 D5 D5:.5 E5:.5 D5:.5 C5:.5 B4 G4 G4 E5 E5:.5 F5:.5 E5:.5 D5:.5 C5 A4 G4:.5 G4:.5 A4 D5 B4 C5:2 \
                G4 C5 C5 C5 B4:2 B4 C5 B4 A4 G4:2 D5 E5 D5:.5 D5:.5 C5:.5 C5:.5 G5 G4 G4:.5 G4:.5 A4 D5 B4 C5:2 \
                G4 C5 C5:.5 D5:.5 C5:.5 B4:.5 A4 A4 A4 D5 D5:.5 E5:.5 D5:.5 C5:.5 B4 G4 G4 E5 E5:.5 F5:.5 E5:.5 D5:.5 C5 A4 G4:.5 G4:.5 A4 D5 B4 C5:2",
        chords: "C F D G E Am F/G C C G Am G C C F/G C C F D G E Am F/G C",
        bells: true,
    },
    Song {
        title: "Mon beau sapin",
        bpm: 104.0,
        beats: 3.0,
        pickup: 1.0,
        notes: "G4 C5:.75 C5:.25 C5:1.5 D5:.5 E5:.75 E5:.25 E5:1.5 E5:.5 D5:.5 E5:.5 F5 B4 D5 C5 -:.5 G5:.5 \
                G5:.5 E5:.5 A5:1.5 G5:.5 G5:.75 F5:.25 F5:1.5 F5:.5 F5:.5 D5:.5 G5:1.5 F5:.5 F5:.75 E5:.25 E5 G4 \
                C5:.75 C5:.25 C5:1.5 D5:.5 E5:.75 E5:.25 E5:1.5 E5:.5 D5:.5 E5:.5 F5 B4 D5 C5",
        chords: "C C G C C G G C C C G C",
        bells: false,
    },
    Song {
        title: "Vive Noël (Deck the Halls)",
        bpm: 168.0,
        beats: 4.0,
        pickup: 0.0,
        notes: "G5:1.5 F5:.5 E5 D5 C5 D5 E5 C5 D5:.5 E5:.5 F5:.5 D5:.5 E5:1.5 D5:.5 C5 B4 C5:2 \
                G5:1.5 F5:.5 E5 D5 C5 D5 E5 C5 D5:.5 E5:.5 F5:.5 D5:.5 E5:1.5 D5:.5 C5 B4 C5:2 \
                D5:1.5 E5:.5 F5 D5 E5:1.5 F5:.5 G5 D5 E5:.5 F#5:.5 G5 A5:.5 B5:.5 C6 B5 A5 G5:2 \
                G5:1.5 F5:.5 E5 D5 C5 D5 E5 C5 A5:.5 A5:.5 A5:.5 A5:.5 G5:1.5 F5:.5 E5 D5 C5:2",
        chords: "C C G/C G/C C C G/C G/C G C C/G D/G C C F/C G/C",
        bells: true,
    },
    Song {
        title: "Joie au monde (Joy to the World)",
        bpm: 104.0,
        beats: 4.0,
        pickup: 0.0,
        notes: "C5 B4:.75 A4:.25 G4:1.5 F4:.5 E4 D4 C4:1.5 G4:.5 A4:1.5 A4:.5 B4:1.5 B4:.5 C5:3.5 \
                C5:.5 C5:.5 B4:.5 A4:.5 G4:.5 G4:.75 F4:.25 E4:.5 C5:.5 C5:.5 B4:.5 A4:.5 G4:.5 G4:.75 F4:.25 E4:.5 E4:.5 \
                E4:.5 E4:.5 E4:.5 E4:.25 F4:.25 G4:1.5 F4:.25 E4:.25 D4:.5 D4:.5 D4:.5 D4:.25 E4:.25 F4:1.5 E4:.25 D4:.25 \
                C4:.5 C5 A4:.5 G4:.75 F4:.25 E4:.5 F4:.5 E4 D4 C4:2",
        chords: "C G/C F/G C C C C G C/F G/C",
        bells: false,
    },
    Song {
        title: "Les anges dans nos campagnes",
        bpm: 126.0,
        beats: 4.0,
        pickup: 0.0,
        notes: "E5 E5 E5 G5 G5:1.5 F5:.5 E5:2 E5 D5 E5 G5 E5:1.5 D5:.5 C5:2 \
                E5 E5 E5 G5 G5:1.5 F5:.5 E5:2 E5 D5 E5 G5 E5:1.5 D5:.5 C5:2 \
                G5:2 A5:.5 G5:.5 F5:.5 E5:.5 F5:2 G5:.5 F5:.5 E5:.5 D5:.5 E5:2 F5:.5 E5:.5 D5:.5 C5:.5 D5:1.5 G4:.5 G4:2 \
                C5 D5 E5 F5 E5:2 D5:2 \
                G5:2 A5:.5 G5:.5 F5:.5 E5:.5 F5:2 G5:.5 F5:.5 E5:.5 D5:.5 E5:2 F5:.5 E5:.5 D5:.5 C5:.5 D5:1.5 G4:.5 G4:2 \
                C5 D5 E5 F5 E5:2 D5:2 C5:4",
        chords: "C G/C C G/C C G/C C G/C C/Am Dm/G C/Am G C/F C/G C/Am Dm/G C/Am G C/F C/G C",
        bells: true,
    },
];

fn semitone(n: &str) -> Option<i32> {
    let b = n.as_bytes();
    let base = match b.first()? {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let (acc, rest) = match b.get(1) {
        Some(b'#') => (1, &n[2..]),
        Some(b'b') => (-1, &n[2..]),
        _ => (0, &n[1..]),
    };
    Some(base + acc + 12 * (rest.parse::<i32>().ok()? + 1))
}

pub fn parse(notes: &str) -> Vec<(Option<i32>, f32)> {
    notes
        .split_whitespace()
        .map(|w| {
            let (n, d) = w.split_once(':').unwrap_or((w, "1"));
            (semitone(n), d.parse().unwrap_or(1.0))
        })
        .collect()
}

fn hz(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// Mélange une lame de boîte à musique dans le tampon.
fn pluck(out: &mut [f32], at: f32, f: f32, vol: f32, decay: f32) {
    let r = RATE as f32;
    let start = (at * r) as usize;
    let n = (decay * 5.0 * r) as usize;
    let partials = [(1.0, 1.0, 1.0), (2.0, 0.28, 0.55), (3.01, 0.16, 0.34), (5.43, 0.14, 0.16), (8.9, 0.05, 0.07)];
    for (k, a, d) in partials {
        let w = TAU * f * k / r;
        if f * k > r * 0.45 {
            continue;
        }
        let m = (n as f32 * d) as usize;
        let fall = (-1.0 / (decay * d * r)).exp();
        let mut env = a * vol;
        // Oscillateur récursif : bien plus rapide qu'un sinus par échantillon.
        let c = 2.0 * w.cos();
        let (mut s1, mut s2) = (-(w).sin(), -(2.0 * w).sin());
        for i in 0..m {
            let s = c * s1 - s2;
            s2 = s1;
            s1 = s;
            let att = (i as f32 / 60.0).min(1.0);
            if let Some(o) = out.get_mut(start + i) {
                *o += s * env * att;
            } else {
                break;
            }
            env *= fall;
        }
    }
}

fn jingle(out: &mut [f32], at: f32, vol: f32, rng: &mut Rng) {
    for k in 0..5 {
        let f = rng.range(4300.0, 7600.0);
        pluck(out, at + rng.f() * 0.018 + k as f32 * 0.004, f, vol * 0.24, 0.045);
    }
}

fn reverb(x: &mut [f32], mix: f32) {
    let mut wet = vec![0.0f32; x.len()];
    for (d, g) in [(1187usize, 0.78f32), (1399, 0.76), (1583, 0.74), (1801, 0.72)] {
        let mut buf = vec![0.0f32; d];
        let mut lp = 0.0;
        for (i, (&s, w)) in x.iter().zip(wet.iter_mut()).enumerate() {
            let y = buf[i % d];
            lp += (y - lp) * 0.55;
            buf[i % d] = s + lp * g;
            *w += y * 0.25;
        }
    }
    for d in [173usize, 367] {
        let mut buf = vec![0.0f32; d];
        for (i, w) in wet.iter_mut().enumerate() {
            let b = buf[i % d];
            let v = *w + b * 0.6;
            buf[i % d] = v;
            *w = b - v * 0.6;
        }
    }
    for (s, w) in x.iter_mut().zip(&wet) {
        *s = *s * (1.0 - mix * 0.4) + w * mix;
    }
}

fn normalize(x: &mut [f32], peak: f32) {
    let m = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    if m > 0.0 {
        let k = peak / m;
        x.iter_mut().for_each(|s| *s *= k);
    }
}

fn chord(n: &str) -> [i32; 3] {
    let minor = n.ends_with('m');
    let root = semitone(&format!("{}3", n.trim_end_matches('m'))).unwrap_or(48);
    [root, root + if minor { 3 } else { 4 }, root + 7]
}

/// Rend un morceau complet en mono.
pub fn render(s: &Song) -> Vec<f32> {
    let q = 60.0 / s.bpm;
    let notes = parse(s.notes);
    let total: f32 = notes.iter().map(|n| n.1).sum();
    let mut out = vec![0.0f32; ((total * q + 2.6) * RATE as f32) as usize];
    let mut rng = Rng::new(77);
    let mut t = 0.0;
    for (i, &(n, d)) in notes.iter().enumerate() {
        if let Some(m) = n {
            // Une octave plus haut : timbre de boîte à musique.
            let v = 0.55 + 0.08 * ((i % 4 == 0) as i32 as f32);
            pluck(&mut out, t * q, hz(m + 12), v, 0.55 + 0.25 * d.min(3.0) * q);
            pluck(&mut out, t * q + 0.006, hz(m), v * 0.33, 0.7);
        }
        t += d;
    }
    for (bar, c) in s.chords.split_whitespace().enumerate() {
        let start = s.pickup + bar as f32 * s.beats;
        let parts: Vec<&str> = c.split('/').collect();
        let len = s.beats / parts.len() as f32;
        for (k, name) in parts.iter().enumerate() {
            let [a, b, e] = chord(name);
            let at = start + k as f32 * len;
            if at >= total {
                break;
            }
            pluck(&mut out, at * q, hz(a), 0.34, 0.9);
            let arp = [a + 12, e + 12, b + 12, e + 12];
            let mut u = 0.5;
            let mut j = 0;
            while u < len && at + u < total {
                pluck(&mut out, (at + u) * q, hz(arp[j % 4]), 0.13, 0.45);
                u += 0.5;
                j += 1;
            }
        }
    }
    if s.bells {
        let mut b = s.pickup;
        while b < total {
            let strong = ((b - s.pickup) / s.beats).fract() < 0.01;
            jingle(&mut out, b * q, if strong { 0.5 } else { 0.28 }, &mut rng);
            b += 1.0;
        }
    }
    reverb(&mut out, 0.34);
    normalize(&mut out, 0.82);
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx {
    Bell,
    Gift,
    Splat,
    Boom,
    Sleigh,
    Train,
    Pop,
}

pub fn effect(e: Sfx) -> Vec<f32> {
    let r = RATE as f32;
    let mut rng = Rng::new(e as u32 + 5);
    let buf = |s: f32| vec![0.0f32; (s * r) as usize];
    match e {
        Sfx::Bell => {
            let mut b = buf(1.8);
            pluck(&mut b, 0.0, 1318.5, 0.7, 0.5);
            pluck(&mut b, 0.09, 1568.0, 0.5, 0.5);
            reverb(&mut b, 0.3);
            normalize(&mut b, 0.5);
            b
        }
        Sfx::Gift => {
            let mut b = buf(2.4);
            for (i, m) in [72, 76, 79, 84, 88, 91].into_iter().enumerate() {
                pluck(&mut b, i as f32 * 0.075, hz(m + 12), 0.6, 0.45);
            }
            jingle(&mut b, 0.45, 0.6, &mut rng);
            jingle(&mut b, 0.58, 0.5, &mut rng);
            reverb(&mut b, 0.35);
            normalize(&mut b, 0.6);
            b
        }
        Sfx::Splat => {
            let mut b = buf(0.32);
            let mut lp = 0.0;
            for (i, s) in b.iter_mut().enumerate() {
                let t = i as f32 / r;
                let k = 0.55 * (-t * 26.0).exp() + 0.03;
                lp += (rng.range(-1.0, 1.0) - lp) * k;
                *s = lp * (-t * 17.0).exp() + (TAU * (150.0 - 220.0 * t) * t).sin() * 0.5 * (-t * 32.0).exp();
            }
            normalize(&mut b, 0.55);
            b
        }
        Sfx::Boom => {
            let mut b = buf(1.5);
            let mut lp = 0.0;
            for (i, s) in b.iter_mut().enumerate() {
                let t = i as f32 / r;
                lp += (rng.range(-1.0, 1.0) - lp) * (0.22 * (-t * 5.0).exp() + 0.02);
                let crackle = if t > 0.25 && rng.chance(0.004) { rng.range(-0.5, 0.5) * (-t * 1.8).exp() } else { 0.0 };
                *s = lp * (-t * 4.2).exp() * 1.6 + crackle * 0.35;
            }
            normalize(&mut b, 0.42);
            b
        }
        Sfx::Sleigh => {
            let mut b = buf(3.4);
            for i in 0..18 {
                let v = 0.55 * (1.0 - (i as f32 / 18.0 - 0.35).abs());
                jingle(&mut b, i as f32 * 0.17, if i % 2 == 0 { v } else { v * 0.6 }, &mut rng);
            }
            reverb(&mut b, 0.25);
            normalize(&mut b, 0.4);
            b
        }
        Sfx::Train => {
            let mut b = buf(1.7);
            for (at, len) in [(0.0f32, 0.35f32), (0.5, 0.85)] {
                for f in [523.0, 659.0, 784.0] {
                    let n = (len * r) as usize;
                    let s0 = (at * r) as usize;
                    for i in 0..n {
                        let t = i as f32 / r;
                        let env = (t * 26.0).min(1.0) * ((len - t) * 14.0).min(1.0);
                        b[s0 + i] += ((TAU * f * t).sin() + 0.3 * (TAU * f * 2.0 * t).sin() + rng.range(-0.12, 0.12)) * env;
                    }
                }
            }
            reverb(&mut b, 0.3);
            normalize(&mut b, 0.3);
            b
        }
        Sfx::Pop => {
            let mut b = buf(0.14);
            for (i, s) in b.iter_mut().enumerate() {
                let t = i as f32 / r;
                *s = (TAU * (420.0 + 2600.0 * t) * t).sin() * (-t * 40.0).exp();
            }
            normalize(&mut b, 0.4);
            b
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque mélodie doit remplir exactement ses mesures.
    #[test]
    fn songs_fill_their_bars() {
        for s in &SONGS {
            let n = parse(s.notes);
            assert!(!s.notes.contains("::"));
            let total: f32 = n.iter().map(|x| x.1).sum();
            let bars = s.chords.split_whitespace().count() as f32;
            let want = bars * s.beats;
            // L'anacrouse remplace la fin de la dernière mesure.
            assert!((total - want).abs() < 0.01, "{} : {total} noires pour {want}", s.title);
        }
    }

    #[test]
    fn audio_is_clean() {
        for s in &SONGS {
            let a = render(s);
            let peak = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(a.iter().all(|x| x.is_finite()) && (0.8..=0.83).contains(&peak), "{} {peak}", s.title);
        }
        for e in [Sfx::Bell, Sfx::Gift, Sfx::Splat, Sfx::Boom, Sfx::Sleigh, Sfx::Train, Sfx::Pop] {
            assert!(effect(e).iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        }
    }
}
