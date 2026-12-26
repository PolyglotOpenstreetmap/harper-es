//! Is a word, as someone wrote it, spelled correctly?
//!
//! Looks the word up, tries to build it from others, and allows a capital at the start of a
//! sentence and all capitals.

use harper_core::spell::Dictionary;

use super::derived::is_derived;

/// Is `word` in the dictionary or built from a word there, with a capitalization that fits how
/// it is written?
pub fn is_correct(dictionary: &impl Dictionary, word: &[char]) -> bool {
    is_listed(dictionary, word)
        || is_derived(dictionary, word)
        || lower_initial(word).is_some_and(|w| is_derived(dictionary, &w))
        || (is_all_caps(word) && is_derived(dictionary, &lower(word)))
}

/// Is `word` in the dictionary itself?
pub fn is_listed(dictionary: &impl Dictionary, word: &[char]) -> bool {
    dictionary
        .get_correct_capitalizations_of(word)
        .any(|spelling| capitalization_allows(spelling, word))
}

pub fn lower(word: &[char]) -> Vec<char> {
    word.iter().flat_map(|c| c.to_lowercase()).collect()
}

fn is_all_caps(word: &[char]) -> bool {
    word.iter().any(|c| c.is_alphabetic()) && word.iter().all(|c| !c.is_lowercase())
}

/// `word` with a lowercase initial, if it has a capital one.
fn lower_initial(word: &[char]) -> Option<Vec<char>> {
    let (first, rest) = word.split_first().filter(|(c, _)| c.is_uppercase())?;
    Some(first.to_lowercase().chain(rest.iter().copied()).collect())
}

/// `word` with a capital initial.
pub fn capitalize(word: &[char]) -> Vec<char> {
    word.iter()
        .take(1)
        .flat_map(|c| c.to_uppercase())
        .chain(word.iter().skip(1).copied())
        .collect()
}

/// May the dictionary spelling `spelling` be written as `written`? Both are the same word up to
/// case.
fn capitalization_allows(spelling: &[char], written: &[char]) -> bool {
    spelling == written
        || is_all_caps(written)
        || lower_initial(written).is_some_and(|w| w == spelling)
}

#[cfg(test)]
mod tests {
    use super::is_correct;
    use crate::spell::spanish_dictionary;

    fn correct(word: &str) -> bool {
        is_correct(&*spanish_dictionary(), &word.chars().collect::<Vec<_>>())
    }

    #[test]
    fn capitals() {
        for word in [
            "casa",
            "Casa",
            "CASA",
            "Madrid",
            "MADRID",
            "Permítame",
            "ÁRBOL",
        ] {
            assert!(correct(word), "{word}");
        }
        for word in ["madrid", "cAsa", "España1"] {
            assert!(!correct(word), "{word}");
        }
    }

    /// Words of one country are right everywhere, and both spellings the academies allow.
    #[test]
    fn every_country_and_every_allowed_spelling() {
        for word in [
            "tenés",
            "querés",
            "coger",
            "vosotros",
            "hicisteis",
            "sólo",
            "solo",
            "éste",
            "este",
            "guion",
            "período",
            "periodo",
            "video",
            "vídeo",
        ] {
            assert!(correct(word), "{word}");
        }
        for word in ["fué", "dió", "tí", "haiga", "cancion", "habia"] {
            assert!(!correct(word), "{word}");
        }
    }
}
