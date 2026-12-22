//! Les textes : surprises, répliques des personnages, calendrier de l'Avent.

use crate::art::Kind;

pub const GIFTS: [&str; 16] = [
    "Une paire de chaussettes. Comme l'an dernier.",
    "Un pull de Noël très moche. Il te va très bien.",
    "Un bon pour une sieste de deux heures.",
    "Un ours en peluche ! Il s'appelle Marcel.",
    "Des papillotes. Il manque déjà celles au praliné.",
    "Un cadeau dans un cadeau. Réessaie !",
    "Un câlin, livré sans piles.",
    "Une boîte de chocolats. Entamée, désolé.",
    "Un puzzle de 2000 pièces, tout blanc.",
    "Un vrai flocon. Ah non, il a fondu.",
    "Une orange, comme à l'époque de mamie.",
    "Une écharpe tricotée par un lutin débutant.",
    "Trois jours de vacances en plus. Dans tes rêves.",
    "Une bougie parfum « feu de cheminée ».",
    "Un bon pour ne pas faire la vaisselle ce soir.",
    "Un renne ! Il attend dehors.",
];

pub fn lines(k: Kind) -> &'static [&'static str] {
    match k {
        Kind::PereNoel => &[
            "Ho ho ho ! Tu as été sage ?",
            "J'ai bien reçu ta lettre. Les 14 pages.",
            "Tu n'aurais pas un biscuit ?",
            "Garé en double file sur le toit, je reviens.",
        ],
        Kind::Bonhomme => &[
            "Ferme la fenêtre, il fait trop chaud !",
            "Quelqu'un a vu ma carotte de rechange ?",
            "Je fonds pour toi.",
            "Le printemps ? Connais pas.",
        ],
        Kind::Renne => &[
            "Mon nez ? C'est du LED basse consommation.",
            "On répète le décollage ce soir.",
            "Une carotte et je te fais un tour gratuit.",
        ],
        Kind::Lutin => &[
            "Plus que 4 millions de paquets à emballer.",
            "Chut, je suis en pause.",
            "C'est moi qui cache tes chaussettes.",
        ],
        Kind::Pingouin => &[
            "Techniquement, je suis un manchot.",
            "On glisse jusqu'à la corbeille ?",
            "Il fait un peu chaud ici, non ?",
        ],
        Kind::PainEpices => &[
            "Pas touche aux boutons, ils sont en sucre.",
            "Évite de me tremper dans ton lait.",
            "Tu ne m'attraperas pas !",
        ],
        Kind::CasseNoisette => &[
            "Garde à vous ! Et passe les noix.",
            "Crac.",
            "Je danse aussi, sur demande.",
        ],
        Kind::Chocolat => &["Attention, c'est chaud.", "Avec supplément guimauves."],
        Kind::Maison => &["Trois pièces, cuisine, murs comestibles."],
        Kind::Chaussette => &["Il reste une clémentine au fond."],
        _ => &[],
    }
}

pub const ADVENT: [(&str, Kind); 24] = [
    ("Quel est le comble pour un bonhomme de neige ? Avoir un coup de chaud.", Kind::Bonhomme),
    ("Défi : envoie un message gentil à quelqu'un que tu n'as pas vu cette année.", Kind::BouleNoel),
    ("Pourquoi les sapins sont-ils nuls en couture ? Ils perdent toujours leurs aiguilles.", Kind::SapinNeige),
    ("Un cristal de neige a six côtés : c'est la forme que prend l'eau en gelant.", Kind::BouleNeige),
    ("Défi : prépare un chocolat chaud avec une pincée de cannelle.", Kind::Chocolat),
    ("C'est la Saint-Nicolas ! Dans l'est de la France, il apporte des pains d'épices.", Kind::PainEpices),
    ("Comment appelle-t-on un renne qui sait tout ? Un renne-seigné.", Kind::Renne),
    ("À Lyon, c'est la Fête des Lumières : des bougies brillent à toutes les fenêtres.", Kind::Lanterne),
    ("Que dit un sapin de mauvaise humeur ? « J'ai les boules. »", Kind::Sapin),
    ("Défi : lance la boîte à musique et fredonne un air jusqu'au bout.", Kind::Cloches),
    ("Au Japon, beaucoup de familles commandent du poulet frit pour Noël.", Kind::Pingouin),
    ("Pourquoi le Père Noël est-il si joyeux ? Il livre une seule nuit par an.", Kind::PereNoel),
    ("C'est la Sainte-Lucie ! En Suède, on défile avec une couronne de bougies.", Kind::Couronne),
    ("Défi : déneige toutes tes fenêtres, rien qu'avec la souris.", Kind::Maison),
    ("Les yeux des rennes changent de couleur : dorés en été, bleus en hiver.", Kind::Renne),
    ("Que mange un bonhomme de neige au petit déjeuner ? Des flocons.", Kind::Bonhomme),
    ("Défi : pose une boule à neige sur ton bureau et secoue-la d'un double-clic.", Kind::BouleNeige),
    ("« Douce nuit » a été chantée pour la première fois en 1818, en Autriche.", Kind::Cloches),
    ("Qu'est-ce qui est blanc et qui monte ? Un flocon qui s'est trompé de sens.", Kind::CasseNoisette),
    ("La bûche de Noël vient d'une vraie bûche, qu'on brûlait toute la nuit.", Kind::Cheminee),
    ("C'est l'hiver ! On est à la nuit la plus longue de l'année, ou presque.", Kind::Chaussette),
    ("Défi : lance une bataille de boules de neige avec Ctrl + Alt + B.", Kind::Lutin),
    ("Plus que deux dodos. Les lutins vérifient la liste une dernière fois.", Kind::Lutin),
    ("C'est ce soir ! Laisse un biscuit près de la cheminée. Joyeux Noël !", Kind::Cadeau),
];

/// Une case s'ouvre à partir de son jour ; en janvier, tout est ouvert.
pub fn can_open(day: u8, month: u32, today: u32) -> bool {
    match month {
        12 => day as u32 <= today,
        1 => true,
        _ => false,
    }
}
