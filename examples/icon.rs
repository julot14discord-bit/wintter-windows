//! Génère assets/app.ico : `cargo run --release --example icon`.
fn main() {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 256];
    let imgs: Vec<Vec<u8>> = sizes.iter().map(|&s| winter::art::icon(s).pm.encode_png().unwrap()).collect();
    let mut o = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for (s, i) in sizes.iter().zip(&imgs) {
        let b = if *s == 256 { 0 } else { *s as u8 };
        o.extend([b, b, 0, 0, 1, 0, 32, 0]);
        o.extend((i.len() as u32).to_le_bytes());
        o.extend(at.to_le_bytes());
        at += i.len() as u32;
    }
    for i in imgs {
        o.extend(i);
    }
    std::fs::write("assets/app.ico", o).unwrap();
}
