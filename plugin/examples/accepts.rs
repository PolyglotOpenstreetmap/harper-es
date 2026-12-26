//! Judges the words of a file, one per line: prints `-word` for one the spell check does not
//! accept and `+word` for one it accepts only because it is built from others
//! (`src/spell/derived.rs`). `scripts/check_data.py coverage` compares the answer with
//! hunspell's.

use harper_es::spell::spanish_dictionary;
use harper_es::spell::words::{is_correct, is_listed};

fn main() {
    let path = std::env::args().nth(1).expect("usage: accepts FILE");
    let dictionary = spanish_dictionary();
    for word in std::fs::read_to_string(path).unwrap().lines() {
        let chars: Vec<char> = word.chars().collect();
        if !is_correct(&*dictionary, &chars) {
            println!("-{word}");
        } else if !is_listed(&*dictionary, &chars) {
            println!("+{word}");
        }
    }
}
