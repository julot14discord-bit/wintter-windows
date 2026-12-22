fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app.ico");
    // Icône, manifeste et infos de version : uniquement pour l'exe Windows.
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        embed_resource::compile_for("assets/app.rc", ["WinterWindows"], embed_resource::NONE)
            .manifest_required()
            .expect("ressources Windows");
    }
}
