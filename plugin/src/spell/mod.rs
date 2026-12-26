//! The Spanish dictionary: a list of words, the ways Spanish builds more of them, and hints for
//! suggestions.

pub mod accents;
pub mod compact_dict;
pub mod derived;
pub mod frequency;
pub mod words;

use std::sync::{Arc, LazyLock};

use harper_core::spell::SuggestionHints;
use harper_core::spell::rune::{AttributeList, parse_word_list};

use compact_dict::{CompactDictionary, expand_in_blocks};

pub const WORD_LIST: &str = include_str!(env!("ES_DICTIONARY"));
const ANNOTATIONS: &str = include_str!(env!("ES_ANNOTATIONS"));

/// Puts what it holds at a multiple of eight bytes, so that the tables of the pack are read in
/// place ([`CompactDictionary::from_static_pack`]).
#[repr(C, align(8))]
struct Aligned<T: ?Sized>(T);
static ALIGNED_PACK: &Aligned<[u8]> = &Aligned(*include_bytes!(env!("ES_PACK_FILE")));

fn pack_stamp() -> u64 {
    env!("ES_PACK_STAMP").parse().unwrap()
}

pub fn attributes() -> AttributeList {
    AttributeList::parse(ANNOTATIONS).expect("Failed to parse the Spanish annotations")
}

/// Expand the word list through the affixes.
pub fn expand_dictionary() -> CompactDictionary {
    let words = parse_word_list(WORD_LIST).expect("Failed to parse the Spanish word list");
    expand_in_blocks(&attributes(), &words)
}

/// The expanded dictionary, written as a pack (see `just bake-pack`).
pub fn bake_pack() -> Vec<u8> {
    expand_dictionary().to_pack(pack_stamp())
}

static DICTIONARY: LazyLock<Arc<CompactDictionary>> = LazyLock::new(|| {
    Arc::new(
        CompactDictionary::from_static_pack(&ALIGNED_PACK.0, pack_stamp())
            .unwrap_or_else(|_| expand_dictionary()),
    )
});

/// The Spanish dictionary, built once.
pub fn spanish_dictionary() -> Arc<CompactDictionary> {
    Arc::clone(&DICTIONARY)
}

static HINTS: LazyLock<SuggestionHints> = LazyLock::new(|| {
    SuggestionHints::from_annotations_json(ANNOTATIONS)
        .expect("Failed to read the Spanish suggestion hints")
});

/// The suggestion hints (REP, MAP, KEY, TRY) from RLA-ES's `es_ES.aff`.
pub fn suggestion_hints() -> &'static SuggestionHints {
    &HINTS
}

/// RLA-ES's replacement table (REP): what people write, and what it should be.
pub fn replacements() -> &'static [(String, String)] {
    static TABLE: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
        let json: serde_json::Value = serde_json::from_str(ANNOTATIONS).unwrap();
        serde_json::from_value(json["suggestions"]["rep"].clone())
            .expect("Failed to read the replacement table")
    });
    &TABLE
}
