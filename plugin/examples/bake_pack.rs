//! Writes the expanded dictionary to `pack/spanish.pack`, which `build.rs` bakes into the module.

fn main() {
    let pack = harper_es::spell::bake_pack();
    std::fs::create_dir_all("pack").unwrap();
    std::fs::write("pack/spanish.pack", &pack).unwrap();
    println!("pack/spanish.pack: {} bytes", pack.len());
}
