//! Winter Windows : transforme Windows en Windows de Noël.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::ui::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Winter Windows ne fonctionne que sous Windows. Aperçus : cargo run --release --example preview");
}
