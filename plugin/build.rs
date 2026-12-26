//! Prepares what the crate includes. After `plugin/build.rs` of sk-spell/harper-sk (Apache-2.0).
//!
//! - the word list and annotations (`../data/dictionary.dict`, `../data/annotations.json`);
//! - `pack/spanish.pack`, the expanded dictionary, if it was baked from exactly these data and
//!   this code, else an empty file: the word list is then expanded at first use;
//! - the frequency classes as an FST map;
//! - the Weir rules in `src/linting/weir_rules/`, once with English messages and once with the
//!   Spanish ones (`messageEs`, `descriptionEs`), and one test per rule.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let data = Path::new("../data");

    let stamp = stamp(data);
    println!("cargo:rustc-env=ES_PACK_STAMP={stamp}");
    pack(&out, stamp);
    for name in ["dictionary.dict", "annotations.json"] {
        let path = fs::canonicalize(data.join(name)).unwrap();
        println!("cargo:rerun-if-changed={}", path.display());
        let key = name.split('.').next().unwrap().to_uppercase();
        println!("cargo:rustc-env=ES_{key}={}", path.display());
    }

    frequency_classes(&data.join("frequency/classes.tsv"), &out);
    weir_rules(&out);
}

fn read(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// Identifies the data and the code a pack was baked from (64-bit FNV-1a).
fn stamp(data: &Path) -> u64 {
    [
        data.join("dictionary.dict"),
        data.join("annotations.json"),
        "src/spell/compact_dict.rs".into(),
        "src/spell/mod.rs".into(),
        "Cargo.lock".into(),
    ]
    .iter()
    .flat_map(|path| read(path).into_bytes())
    .fold(0xcbf2_9ce4_8422_2325, |hash: u64, b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn pack(out: &Path, stamp: u64) {
    println!("cargo:rerun-if-changed=pack/spanish.pack");
    let bytes = fs::read("pack/spanish.pack").unwrap_or_default();
    // A pack starts with a magic, its format and its stamp (`CompactDictionary::to_pack`).
    let current = bytes.len() >= 16 && bytes[8..16] == stamp.to_le_bytes();
    if !bytes.is_empty() && !current {
        println!("cargo:warning=pack/spanish.pack is stale; run `just bake-pack`");
    }
    let dest = out.join("spanish.pack");
    fs::write(&dest, if current { &bytes[..] } else { &[] }).unwrap();
    println!("cargo:rustc-env=ES_PACK_FILE={}", dest.display());
}

/// The `word<TAB>class` lines as an FST map.
fn frequency_classes(source: &Path, out: &Path) {
    let text = read(source);
    let mut rows: Vec<(&str, u64)> = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_once('\t').expect("word<TAB>class"))
        .map(|(word, class)| (word, class.parse().unwrap()))
        .collect();
    rows.sort_unstable();
    let mut builder = fst::MapBuilder::memory();
    for (word, class) in rows {
        builder.insert(word, class).unwrap();
    }
    let dest = out.join("FREQUENCY_FST");
    fs::write(&dest, builder.into_inner().unwrap()).unwrap();
    println!("cargo:rustc-env=ES_FREQUENCY_FST={}", dest.display());
}

fn weir_rules(out: &Path) {
    let dir = Path::new("src/linting/weir_rules");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "weir"))
        .collect();
    files.sort();

    let mut table = String::from("&[\n");
    let mut tests = String::new();
    for file in &files {
        let name = file.file_stem().unwrap().to_str().unwrap();
        let english = read(file);
        let spanish = in_spanish(name, &english);
        writeln!(table, "    ({name:?}, {spanish:?}, {english:?}),").unwrap();
        writeln!(
            tests,
            "#[test]\n#[allow(non_snake_case)]\nfn {name}() {{ super::run_tests({name:?}); }}"
        )
        .unwrap();
    }
    table.push(']');
    fs::write(out.join("weir_rules.rs"), table).unwrap();
    fs::write(out.join("weir_tests.rs"), tests).unwrap();
}

/// The rule with its Spanish message and description in place of the English ones.
fn in_spanish(name: &str, source: &str) -> String {
    let line_of = |key: &str| {
        source
            .lines()
            .find(|l| l.starts_with(&format!("let {key} ")))
            .unwrap_or_else(|| panic!("{name}.weir has no `let {key} \"...\"`"))
    };
    ["message", "description"]
        .iter()
        .fold(source.to_owned(), |text, key| {
            let spanish = line_of(&format!("{key}Es")).replacen(&format!("{key}Es"), key, 1);
            text.replacen(line_of(key), &spanish, 1)
        })
}
