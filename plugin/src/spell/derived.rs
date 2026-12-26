//! Words Spanish builds from others, which no list has all of.
//!
//! - pronouns joined to a verb: *permita* + *me* → *permítame*, *vamos* + *nos* → *vámonos*;
//! - superlatives: *bello* → *bellísimo*, *amable* → *amabilísimo*;
//! - adverbs: *romántica* → *románticamente*;
//! - prefixes: *anti* + *robo* → *antirrobo*, *super* + *héroe* → *superhéroe*.
//!
//! RLA-ES lists the most common of these and hunspell rejects the rest, so this goes beyond
//! hunspell; `scripts/check_data.py coverage` reports these words apart.

use harper_core::spell::Dictionary;

use super::accents::{is_vowel, plain, stressed_vowel, with_accent, write_with_stress};

/// The pronouns that may stand together after a verb, in the order they come in.
const PRONOUNS: &[&str] = &[
    "me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les", "melo", "mela", "melos",
    "melas", "mele", "meles", "telo", "tela", "telos", "telas", "tele", "teles", "teme", "tenos",
    "selo", "sela", "selos", "selas", "sele", "seles", "seme", "sete", "senos", "noslo", "nosla",
    "noslos", "noslas", "nosle", "nosles", "oslo", "osla", "oslos", "oslas", "semelo", "semela",
    "semelos", "semelas", "setelo", "setela", "setelos", "setelas", "senoslo", "senosla",
    "senoslos", "senoslas", "temelo", "temela", "temelos", "temelas",
];

/// The endings of the verb forms that take a pronoun behind them: infinitive, gerund and
/// imperative. Without accents.
const VERB_ENDINGS: &[&str] = &[
    "ar", "er", "ir", "ando", "endo", "a", "e", "i", "an", "en", "ad", "ed", "id", "mos",
];

/// Imperatives with another ending.
const SHORT_IMPERATIVES: &[&str] = &["pon", "haz", "sal", "ten", "ven"];

/// Forms the word list does not mark as verbs.
const IRREGULAR: &[&str] = &[
    "da", "de", "den", "di", "estate", "ir", "va", "vamos", "vayamos", "ve",
];

const PREFIXES: &[&str] = &[
    "anti", "auto", "bio", "ex", "hiper", "inter", "macro", "maxi", "mega", "micro", "mini",
    "multi", "neo", "pos", "post", "pre", "pseudo", "semi", "seudo", "sub", "super", "ultra",
    "vice",
];

/// Shorter rests make words out of typing errors (*subir*, *prever*).
const MIN_PREFIXED: usize = 5;

/// Is `word`, in lowercase, built correctly from a word of `dictionary`?
pub fn is_derived(dictionary: &impl Dictionary, word: &[char]) -> bool {
    word.len() >= 4
        && word.iter().all(|c| c.is_alphabetic() && c.is_lowercase())
        && (has_pronouns(dictionary, word)
            || is_superlative(dictionary, word)
            || is_adverb(dictionary, word)
            || is_prefixed(dictionary, word))
        // *Automatico*, *petalos*: a listed word without its accent is no other word. But
        // *detente* is, next to *detenté*.
        && !(plain(word) == word && accent_corrections(word, |w| dictionary.contains_exact_word(w))
            .iter()
            .any(|w| plain(&w[..w.len() - 1]) != w[..w.len() - 1]))
}

fn strip_suffix<'a>(word: &'a [char], suffix: &str) -> Option<&'a [char]> {
    let cut = word.len().checked_sub(suffix.chars().count())?;
    word[cut..]
        .iter()
        .copied()
        .eq(suffix.chars())
        .then_some(&word[..cut])
}

fn strip_prefix<'a>(word: &'a [char], prefix: &str) -> Option<&'a [char]> {
    let cut = prefix.chars().count();
    (word.len() > cut && word[..cut].iter().copied().eq(prefix.chars())).then(|| &word[cut..])
}

fn is_verb_that_takes_pronouns(dictionary: &impl Dictionary, verb: &[char]) -> bool {
    let bare = plain(verb);
    let ends_like = |endings: &[&str]| {
        endings
            .iter()
            .any(|e| strip_suffix(&bare, e).is_some_and(|stem| !stem.is_empty()))
    };
    // *Mantén* and *compón* have an accent, *almacen* and *versal* have not.
    let is_irregular = SHORT_IMPERATIVES
        .iter()
        .any(|e| strip_suffix(&bare, e).is_some_and(|stem| stem.is_empty() || bare != verb))
        || IRREGULAR.iter().any(|v| bare.iter().copied().eq(v.chars()));
    (is_irregular || ends_like(VERB_ENDINGS))
        && dictionary.contains_exact_word(verb)
        && (is_irregular
            || dictionary
                .get_word_metadata(verb)
                .is_some_and(|m| m.is_verb()))
}

/// Is `verb`, which ends in a stressed vowel, an imperative of *vos*: *quitá*, *comé*, *decí*?
/// *Quité* and *comí* look the same but are past tenses, which take no pronoun behind them.
fn is_vos_imperative(dictionary: &impl Dictionary, verb: &[char]) -> bool {
    let [stem @ .., last] = verb else {
        return false;
    };
    let infinitive: Vec<char> = stem.iter().copied().chain([*last, 'r']).collect();
    dictionary.contains_exact_word(&plain(&infinitive))
}

/// Every way to put an accent on one vowel of `bare`, and none.
fn accentuations(bare: &[char]) -> impl Iterator<Item = Vec<char>> {
    std::iter::once(bare.to_vec()).chain(
        (0..bare.len())
            .filter(|&i| is_vowel(bare, i))
            .map(|i| with_accent(bare, i)),
    )
}

fn has_pronouns(dictionary: &impl Dictionary, word: &[char]) -> bool {
    let whole = plain(word);
    PRONOUNS.iter().any(|pronouns| {
        let Some(stem) = strip_suffix(&whole, pronouns).filter(|s| s.len() >= 2) else {
            return false;
        };
        // *Vamos* loses its *-s* before *nos* and *se*, and *sentad* its *-d* before *os*.
        let dropped = match *pronouns {
            p if p.starts_with("os") => Some('d'),
            p if stem.ends_with(&['m', 'o']) && (p.starts_with("nos") || p.starts_with("se")) => {
                Some('s')
            }
            _ => None,
        };
        let full: Vec<char> = stem.iter().copied().chain(dropped).collect();
        accentuations(&full).any(|verb| {
            // A cheap test first: the stress says what the word has to look like.
            stressed_vowel(&verb)
                .is_some_and(|at| at < stem.len() && write_with_stress(&whole, at) == word)
                && is_verb_that_takes_pronouns(dictionary, &verb)
                && (!matches!(verb.last(), Some('á' | 'é' | 'í'))
                    || verb.len() < 3
                    || is_vos_imperative(dictionary, &verb))
        })
    })
}

fn is_adjective(dictionary: &impl Dictionary, stem: &[char], ending: &str) -> bool {
    let with = |e: &str| stem.iter().copied().chain(e.chars()).collect::<Vec<_>>();
    match ending {
        "o" => {
            dictionary.contains_exact_word(&with("o")) && dictionary.contains_exact_word(&with("a"))
        }
        e => dictionary.contains_exact_word(&with(e)),
    }
}

fn is_superlative(dictionary: &impl Dictionary, word: &[char]) -> bool {
    let Some(stem) = ["ísimo", "ísima", "ísimos", "ísimas"]
        .iter()
        .find_map(|e| strip_suffix(word, e))
        .filter(|s| s.len() >= 3)
    else {
        return false;
    };
    let changed = |from: &str, to: &str| {
        strip_suffix(stem, from).map(|s| s.iter().copied().chain(to.chars()).collect::<Vec<_>>())
    };
    // *Riquísimo* is *rico*, *larguísimo* *largo*, *felicísimo* *feliz*, *amabilísimo* *amable*.
    let stems = [changed("qu", "c"), changed("gu", "g")];
    let bare_match = |stem: &[char]| {
        accentuations(stem).any(|s| {
            ["o", "e", ""]
                .iter()
                .any(|e| is_adjective(dictionary, &s, e))
        })
    };
    // *Ricísimo* is wrong.
    if !stem.ends_with(&['c']) && !stem.ends_with(&['g']) && bare_match(stem) {
        return true;
    }
    stems.iter().flatten().any(|s| bare_match(s))
        || [changed("c", "z"), changed("bil", "ble")]
            .iter()
            .flatten()
            .any(|s| dictionary.contains_exact_word(s))
}

fn is_adverb(dictionary: &impl Dictionary, word: &[char]) -> bool {
    let Some(base) = strip_suffix(word, "mente").filter(|b| b.len() >= 4) else {
        return false;
    };
    match base {
        [stem @ .., 'a'] => {
            // The *ultima* of *ultimo una frase* is a verb, and so is *publica*.
            let is_verb = !stem.ends_with(&['a', 'd'])
                && !stem.ends_with(&['i', 'd'])
                && dictionary
                    .get_word_metadata(base)
                    .is_some_and(|m| m.is_verb());
            (!is_verb && is_adjective(dictionary, stem, "o"))
                || (stem.ends_with(&['r']) && dictionary.contains_exact_word(base))
        }
        [.., 'e'] => {
            dictionary.contains_exact_word(base)
                && !dictionary
                    .get_word_metadata(base)
                    .is_some_and(|m| m.is_verb())
        }
        [.., 'l' | 'r' | 'z'] => dictionary.contains_exact_word(base),
        _ => false,
    }
}

fn is_prefixed(dictionary: &impl Dictionary, word: &[char]) -> bool {
    PREFIXES.iter().any(|prefix| {
        let Some(rest) = strip_prefix(word, prefix) else {
            return false;
        };
        if rest.len() < MIN_PREFIXED {
            return false;
        }
        let after_vowel = prefix.ends_with(['a', 'e', 'i', 'o']);
        let rest = match rest {
            // *Antirrobo*, not *antirobo*.
            ['r', r @ ..] if after_vowel => match r {
                ['r', ..] => r,
                _ => return false,
            },
            _ => rest,
        };
        dictionary.contains_exact_word(rest)
    })
}

/// `word` with an accent added, moved or taken away, where that makes it a word:
/// *permitame* → *permítame*.
pub fn accent_corrections(word: &[char], is_word: impl Fn(&[char]) -> bool) -> Vec<Vec<char>> {
    accentuations(&plain(word))
        .filter(|w| w != word && is_word(w))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{accent_corrections, is_derived};
    use crate::spell::spanish_dictionary;

    fn derived(word: &str) -> bool {
        is_derived(&*spanish_dictionary(), &word.chars().collect::<Vec<_>>())
    }

    #[test]
    fn pronouns_after_a_verb() {
        for word in [
            "permítame",
            "vámonos",
            "hagámoslo",
            "quítame",
            "pruébalo",
            "llévatelo",
            "decírselo",
            "cómpramelo",
            "considerándolo",
            "dígaselo",
            "sentaos",
            "rendíos",
            "detente",
            "dame",
            "dele",
            "póntelo",
            "hazlo",
            "dímelo",
            "oírlo",
            "envíaselo",
            "castiguémosle",
            // Of *vos*: *quitá* + *me*.
            "quitame",
            "decime",
        ] {
            assert!(derived(word), "{word}");
        }
        for word in [
            "permitame",
            "vamonos",
            "dáme",
            "déle",
            "hazló",
            "hablaronle",
            "sentados",
            "callese",
            "petalos",
            "debiles",
        ] {
            assert!(!derived(word), "{word}");
        }
    }

    #[test]
    fn superlatives_and_adverbs() {
        for word in [
            "bellísimo",
            "riquísimas",
            "larguísimo",
            "felicísimo",
            "amabilísimo",
            "rapidísimo",
            "románticamente",
            "creativamente",
            "éticamente",
        ] {
            assert!(derived(word), "{word}");
        }
        for word in [
            "bellisimo",
            "ricísimo",
            "exáctamente",
            "sólamente",
            "romanticamente",
            "ultimamente",
            "publicamente",
        ] {
            assert!(!derived(word), "{word}");
        }
    }

    #[test]
    fn prefixes() {
        for word in [
            "antirrobo",
            "superhéroe",
            "exministro",
            "ultraderechista",
            "subregión",
        ] {
            assert!(derived(word), "{word}");
        }
        for word in ["antirobo", "automatico", "antíguo", "superbien2", "prevéer"] {
            assert!(!derived(word), "{word}");
        }
    }

    #[test]
    fn accents_are_put_right() {
        let fixed = |word: &str| {
            let word: Vec<char> = word.chars().collect();
            accent_corrections(&word, |w| is_derived(&*spanish_dictionary(), w))
                .iter()
                .map(|w| w.iter().collect::<String>())
                .collect::<Vec<_>>()
        };
        assert_eq!(fixed("permitame"), ["permítame"]);
        assert_eq!(fixed("sólamente"), ["solamente"]);
        assert_eq!(fixed("kasa"), Vec::<String>::new());
    }
}
