//! Toutes les illustrations du logiciel, dessinées en vectoriel par le code.

mod decor;
mod scene;

pub use decor::draw as draw_decor;
pub use scene::*;

use crate::canvas::Canvas;
use crate::gfx::Sprite;
use serde::{Deserialize, Serialize};

/// Nombre d'images dans la boucle d'animation d'un objet.
pub const FRAMES: usize = 24;
/// Durée d'une boucle en secondes.
pub const LOOP: f32 = 2.4;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Sapin,
    SapinNeige,
    Bonhomme,
    Cadeau,
    PereNoel,
    Renne,
    Lutin,
    Pingouin,
    PainEpices,
    Maison,
    SucreOrge,
    BouleNeige,
    Cheminee,
    Lanterne,
    Chocolat,
    CasseNoisette,
    Couronne,
    Chaussette,
    Cloches,
    BouleNoel,
    Compte,
}

pub const KINDS: [Kind; 21] = [
    Kind::Sapin,
    Kind::Bonhomme,
    Kind::Cadeau,
    Kind::PereNoel,
    Kind::Renne,
    Kind::Lutin,
    Kind::Pingouin,
    Kind::PainEpices,
    Kind::CasseNoisette,
    Kind::Maison,
    Kind::Cheminee,
    Kind::SapinNeige,
    Kind::BouleNeige,
    Kind::Lanterne,
    Kind::Chocolat,
    Kind::SucreOrge,
    Kind::Compte,
    Kind::Couronne,
    Kind::Chaussette,
    Kind::Cloches,
    Kind::BouleNoel,
];

pub struct Info {
    pub name: &'static str,
    /// Dimensions du dessin (unités logiques à l'échelle 1).
    pub w: f32,
    pub h: f32,
    /// Distance entre le bas du dessin et le sol sur lequel il repose.
    pub foot: f32,
    /// Objet suspendu : ne tombe pas.
    pub hanging: bool,
    /// Personnage capable de se promener.
    pub alive: bool,
    /// Nombre de couleurs disponibles.
    pub variants: u8,
}

impl Kind {
    pub fn info(self) -> Info {
        let i = |name, w, h, variants| Info { name, w, h, foot: 8.0, hanging: false, alive: false, variants };
        let hang = |i: Info| Info { hanging: true, foot: 0.0, ..i };
        let alive = |i: Info| Info { alive: true, ..i };
        match self {
            Kind::Sapin => i("Sapin décoré", 200.0, 260.0, 3),
            Kind::SapinNeige => i("Sapin enneigé", 170.0, 220.0, 1),
            Kind::Bonhomme => alive(i("Bonhomme de neige", 170.0, 200.0, 3)),
            Kind::Cadeau => i("Cadeau", 130.0, 130.0, 5),
            Kind::PereNoel => alive(i("Père Noël", 170.0, 205.0, 1)),
            Kind::Renne => alive(i("Renne", 150.0, 195.0, 1)),
            Kind::Lutin => alive(i("Lutin", 120.0, 175.0, 3)),
            Kind::Pingouin => alive(i("Pingouin", 120.0, 150.0, 3)),
            Kind::PainEpices => alive(i("Pain d'épices", 120.0, 150.0, 1)),
            Kind::Maison => i("Maison gourmande", 220.0, 210.0, 1),
            Kind::SucreOrge => i("Sucre d'orge", 80.0, 150.0, 3),
            Kind::BouleNeige => i("Boule à neige", 150.0, 170.0, 3),
            Kind::Cheminee => i("Cheminée", 230.0, 220.0, 1),
            Kind::Lanterne => i("Lanterne", 100.0, 170.0, 3),
            Kind::Chocolat => i("Chocolat chaud", 130.0, 150.0, 3),
            Kind::CasseNoisette => alive(i("Casse-noisette", 100.0, 210.0, 3)),
            Kind::Couronne => hang(i("Couronne", 180.0, 190.0, 1)),
            Kind::Chaussette => hang(i("Chaussette", 110.0, 160.0, 3)),
            Kind::Cloches => hang(i("Cloches", 150.0, 150.0, 1)),
            Kind::BouleNoel => hang(i("Boule de Noël", 90.0, 150.0, 5)),
            Kind::Compte => i("Compte à rebours", 190.0, 190.0, 1),
        }
    }
}

/// Marges autour du dessin pour les halos et les animations.
pub const PAD_X: f32 = 22.0;
pub const PAD_TOP: f32 = 38.0;

/// Texte affiché sur le panneau du compte à rebours.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct Countdown {
    pub big: String,
    pub small: String,
}

impl Countdown {
    /// `yday` : (année, mois, jour).
    pub fn for_date(y: i32, m: u32, d: u32) -> Self {
        let mk = |a: &str, b: &str| Countdown { big: a.into(), small: b.into() };
        match (m, d) {
            (12, 25) => mk("Joyeux", "Noël !"),
            (12, 31) => mk("J-1", "avant l'an neuf"),
            (12, 26..=30) => mk(&format!("J-{}", 32 - d), "avant l'an neuf"),
            (1, 1..=6) => mk("Bonne", &format!("année {y} !")),
            _ => {
                let n = days(y, 12, 25) - days(y, m, d);
                mk(&format!("J-{n}"), "avant Noël")
            }
        }
    }
}

/// Numéro de jour (algorithme de Howard Hinnant).
fn days(y: i32, m: u32, d: u32) -> i32 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i32 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i32 - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy
}

/// Dessine un objet dans un sprite dont une unité logique vaut `scale` pixels.
/// `act` : progression 0..1 de l'animation spéciale (double-clic).
pub fn render_decor(k: Kind, variant: u8, scale: f32, t: f32, act: Option<f32>, cd: &Countdown) -> Sprite {
    let i = k.info();
    let mut cv = Canvas::scaled(i.w + PAD_X * 2.0, i.h + PAD_TOP, scale);
    cv.ts = cv.ts.pre_translate(PAD_X, PAD_TOP);
    draw_decor(&mut cv, k, variant, t, act, cd);
    cv.sprite()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown() {
        assert_eq!(Countdown::for_date(2026, 12, 22).big, "J-3");
        assert_eq!(Countdown::for_date(2026, 12, 24).big, "J-1");
        assert_eq!(Countdown::for_date(2026, 12, 25).big, "Joyeux");
        assert_eq!(Countdown::for_date(2026, 12, 30).big, "J-2");
        assert_eq!(Countdown::for_date(2027, 1, 1).small, "année 2027 !");
        assert_eq!(Countdown::for_date(2027, 1, 7).big, "J-352");
        assert_eq!(Countdown::for_date(2028, 2, 28).big, "J-301");
    }
}
