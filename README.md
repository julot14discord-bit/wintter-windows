# Winter Windows

Transforme Windows en Windows de Noël : la neige tombe et s'accumule sur tes
fenêtres, et tu décores ton bureau avec des sapins, des cadeaux, des bonshommes
de neige… Écrit en Rust, un seul fichier `.exe`, rien à installer.

![Le bureau décoré](docs/bureau.jpg)

## Lancer

Télécharge [`dist/WinterWindows.exe`](dist/WinterWindows.exe) et double-clique
dessus (Windows 10 ou 11, 64 bits). Le fichier n'étant pas signé, Windows peut
afficher « Windows a protégé votre ordinateur » : clique sur **Informations
complémentaires**, puis **Exécuter quand même**.

Ferme le panneau, la magie continue : l'icône reste près de l'horloge.

## Ce qu'il y a dedans

- **Neige** qui se pose sur les fenêtres et la barre des tâches. Secoue une
  fenêtre et sa neige tombe ; passe la souris dessus pour la balayer. Glaçons
  sous les fenêtres.
- **21 objets** à poser sur le bureau : sapins, bonhomme, cadeaux, Père Noël,
  renne, lutin, pingouin, cheminée, boule à neige, compte à rebours… Ils tombent,
  tiennent debout sur les fenêtres et suivent leurs déplacements.
- **Père Noël en traîneau** qui lâche des cadeaux en parachute, **petit train**
  chasse-neige, guirlande lumineuse, givre, lumières autour de la fenêtre active,
  poussière d'étoiles.
- **Bataille de boules de neige**, feu d'artifice, calendrier de l'Avent.
- Boîte à musique (7 airs traditionnels), bruitages, curseur et fond d'écran de
  Noël.

![L'atelier de Noël](docs/atelier.jpg)

## Commandes

| Geste | Effet |
| --- | --- |
| Glisser un objet | Le déplacer ou le lancer |
| Double-clic sur un objet | Surprise |
| Clic droit sur un objet | Couleur, taille, promenade, dupliquer, enlever |
| Molette sur un objet | Changer sa taille |
| Ctrl + Alt + N | Tout cacher ou tout montrer |
| Ctrl + Alt + B | Bataille de boules de neige (Échap pour arrêter) |
| Clic sur l'icône près de l'horloge | Ouvrir l'atelier (clic droit : menu et Quitter) |

La neige se met en pause quand une application passe en plein écran. Le curseur
et le fond d'écran d'origine reviennent quand on quitte le programme. S'il est
tué par le Gestionnaire des tâches, relance-le puis quitte-le normalement.

Les réglages sont dans `%APPDATA%\WinterWindows`. Le programme n'utilise pas
Internet.

## Compiler

Sous Windows, avec [Rust](https://rustup.rs) :

```
cargo build --release
```

Depuis Linux, avec `gcc-mingw-w64` :

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

`cargo test --lib` lance les tests ; `cargo run --release --example preview`
dessine tous les objets et effets dans `preview/`, sans Windows.

Polices : Mountains of Christmas (Apache 2.0) et Nunito (OFL), licences dans
`assets/fonts`.
