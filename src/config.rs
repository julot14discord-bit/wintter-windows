//! Réglages enregistrés entre deux lancements.

use crate::art::Kind;
use crate::world::Params;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DecorCfg {
    pub kind: Kind,
    #[serde(default)]
    pub variant: u8,
    pub x: i32,
    pub y: i32,
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub flip: bool,
    /// Se promène sur les fenêtres et la barre des tâches.
    #[serde(default)]
    pub walk: bool,
    /// Reste derrière les fenêtres.
    #[serde(default)]
    pub behind: bool,
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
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
    pub frost: bool,
    pub cursor: bool,
    pub wallpaper: bool,
    pub gravity: bool,
    pub music: bool,
    pub sounds: bool,
    pub volume: f32,
    pub song: usize,
    /// Se cache pendant les jeux et vidéos plein écran.
    pub hide_fullscreen: bool,
    /// Limite l'animation à 30 images par seconde.
    pub eco: bool,
    pub decors: Vec<DecorCfg>,
    pub advent_year: i32,
    pub advent_opened: Vec<u8>,
    pub first_run: bool,
    /// Fond d'écran d'origine, remis à la fermeture.
    pub old_wallpaper: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            snow: true,
            amount: 0.45,
            wind: 0.35,
            pile: true,
            pile_height: 0.5,
            icicles: true,
            garland: true,
            window_lights: false,
            santa: true,
            train: true,
            trail: false,
            frost: true,
            cursor: true,
            wallpaper: false,
            gravity: true,
            music: false,
            sounds: true,
            volume: 0.5,
            song: 0,
            hide_fullscreen: true,
            eco: false,
            decors: Vec::new(),
            advent_year: 0,
            advent_opened: Vec::new(),
            first_run: true,
            old_wallpaper: None,
        }
    }
}

impl Config {
    pub fn load(p: &Path) -> Config {
        let mut c = std::fs::read_to_string(p).map_or_else(|_| Config::default(), |s| Config::parse(&s));
        c.sanitize();
        c
    }

    /// Lecture réglage par réglage : une valeur illisible est ignorée sans
    /// faire perdre les autres.
    fn parse(s: &str) -> Config {
        use serde_json::Value;
        if let Ok(c) = serde_json::from_str(s) {
            return c;
        }
        let mut c = Config::default();
        let Ok(Value::Object(read)) = serde_json::from_str::<Value>(s) else { return c };
        let Ok(mut good) = serde_json::to_value(&c) else { return c };
        for (k, mut v) in read {
            if let ("decors", Value::Array(l)) = (k.as_str(), &mut v) {
                l.retain(|d| serde_json::from_value::<DecorCfg>(d.clone()).is_ok());
            }
            let old = good.get(&k).cloned();
            good[&k] = v;
            match serde_json::from_value(good.clone()) {
                Ok(n) => c = n,
                Err(_) => good[&k] = old.unwrap_or(Value::Null),
            }
        }
        c
    }

    /// Un fichier modifié à la main ne doit pas pouvoir bloquer le programme.
    pub fn sanitize(&mut self) {
        for v in [&mut self.amount, &mut self.wind, &mut self.pile_height, &mut self.volume] {
            *v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.5 };
        }
        self.song %= crate::music::SONGS.len();
        self.decors.truncate(60);
        for d in &mut self.decors {
            d.scale = if d.scale.is_finite() { d.scale.clamp(0.35, 2.5) } else { 1.0 };
        }
    }

    /// Écriture atomique : jamais de fichier à moitié enregistré.
    pub fn save(&self, p: &Path) -> std::io::Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp: PathBuf = p.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default())?;
        std::fs::rename(&tmp, p)
    }

    pub fn params(&self) -> Params {
        Params {
            snow: self.snow,
            amount: self.amount,
            wind: self.wind,
            pile: self.pile,
            pile_height: self.pile_height,
            icicles: self.icicles,
            garland: self.garland,
            window_lights: self.window_lights,
            santa: self.santa,
            train: self.train,
            trail: self.trail,
        }
    }

    /// Le bouton « Noël total ».
    pub fn all_on(&mut self) {
        for b in [
            &mut self.snow, &mut self.pile, &mut self.icicles, &mut self.garland, &mut self.window_lights,
            &mut self.santa, &mut self.train, &mut self.trail, &mut self.frost, &mut self.cursor,
            &mut self.wallpaper, &mut self.music,
        ] {
            *b = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_bad_files() {
        let dir = std::env::temp_dir().join(format!("winter-test-{}", std::process::id()));
        let p = dir.join("config.json");
        let mut c = Config { amount: 0.8, ..Default::default() };
        c.decors.push(DecorCfg { kind: Kind::Sapin, variant: 1, x: 5, y: -9, scale: 1.2, flip: true, walk: false, behind: true });
        c.save(&p).unwrap();
        assert_eq!(Config::load(&p), c);
        std::fs::write(&p, "{pas du json").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        std::fs::write(&p, r#"{"amount": 99, "song": 1000, "decors":[{"kind":"sapin","x":1,"y":2,"scale":500}]}"#).unwrap();
        let c = Config::load(&p);
        assert!(c.amount == 1.0 && c.song < crate::music::SONGS.len() && c.decors[0].scale == 2.5);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_bad_value_keeps_the_rest() {
        let c = Config::parse(
            r#"{"amount": 0.9, "wind": "fort", "first_run": false, "inconnu": 3, "old_wallpaper": "C:\\a.jpg",
            "decors": [{"kind":"licorne","variant":0,"x":1,"y":2,"scale":1.0,"flip":false,"walk":false,"behind":false},
                       {"kind":"sapin","variant":1,"x":5,"y":6,"scale":1.0,"flip":false,"walk":false,"behind":false}]}"#,
        );
        assert_eq!(c.amount, 0.9);
        assert_eq!(c.wind, Config::default().wind);
        assert!(!c.first_run);
        assert_eq!(c.old_wallpaper.as_deref(), Some("C:\\a.jpg"));
        assert_eq!(c.decors.len(), 1);
        assert_eq!(c.decors[0].kind, Kind::Sapin);
    }
}
