//! `SpanishSpellCheck`: words that are not in the dictionary and are not built from one either.

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::spell::{Dictionary, SuggestionHints, suggest_correct_spelling_with_hints};
use harper_core::{Document, Span, Token};

use super::spacing::UNITS;
use crate::messages::MessageLanguage;
use crate::parsers::is_abbreviation;
use crate::spell::derived::accent_corrections;
use crate::spell::frequency::frequency_class;
use crate::spell::suggestion_hints;
use crate::spell::words::{capitalize, is_correct, is_listed, lower};

const MAX_SUGGESTIONS: usize = 5;

/// How many words near the misspelling are ranked. The search cuts its results in alphabetical
/// order, so a small limit would drop good ones.
const CANDIDATE_LIMIT: usize = 200;

/// Nothing longer gets suggestions: looking for them gets expensive with the length.
const MAX_SUGGESTED_LEN: usize = 40;

/// Prefixes that stand before a hyphen as a word: *ex-Yugoslavia*, *anti-OTAN*.
const OPEN_PREFIXES: &[&str] = &[
    "anti", "auto", "bio", "ex", "hiper", "inter", "macro", "micro", "mini", "multi", "neo",
    "post", "pre", "pro", "pseudo", "semi", "sub", "super", "ultra", "vice",
];

/// Letters that sound alike, which the replacement table of RLA-ES (REP) leaves out. `^` is the
/// start of the word.
const SOUND_ALIKE: &[(&str, &str)] = &[
    ("b", "v"),
    ("v", "b"),
    ("^", "h"),
    ("h", ""),
    ("s", "c"),
    ("c", "s"),
    ("s", "z"),
    ("z", "s"),
    ("z", "c"),
    ("g", "j"),
    ("j", "g"),
    ("k", "c"),
    ("w", "gü"),
    ("nb", "mb"),
    ("np", "mp"),
    ("rr", "r"),
    ("r", "rr"),
    ("n", "ñ"),
    ("ny", "ñ"),
    ("ni", "ñ"),
    ("q", "qu"),
];

/// The endings of ordinals and the like, written against a digit: *3.er*, *1.º*.
const AFTER_A_NUMBER: &[&str] = &["º", "ª", "er", "os", "as"];

/// The first part of an adjective of two: *político-económico*, *franco-alemán*. It ends in
/// *-o* and keeps its accent.
const FIRST_PARTS: &[&str] = &[
    "afro", "anglo", "austro", "euro", "franco", "greco", "hispano", "ibero", "indo", "italo",
    "ítalo", "judeo", "latino", "luso", "socio",
];

pub struct SpanishSpellCheck<T: Dictionary> {
    dictionary: T,
    hints: &'static SuggestionHints,
    language: MessageLanguage,
}

impl<T: Dictionary> SpanishSpellCheck<T> {
    pub fn new(dictionary: T, language: MessageLanguage) -> Self {
        Self {
            dictionary,
            hints: suggestion_hints(),
            language,
        }
    }

    fn message(&self, word: &str, suggestions: &[String]) -> String {
        let listed = suggestions.join(", ");
        match (self.language, suggestions.is_empty()) {
            (MessageLanguage::Spanish, true) => format!("«{word}» no está en el diccionario."),
            (MessageLanguage::Spanish, false) => {
                format!("«{word}» puede estar mal escrito. ¿Quería decir: {listed}?")
            }
            (MessageLanguage::English, true) => {
                format!("“{word}” is not in the Spanish dictionary.")
            }
            (MessageLanguage::English, false) => {
                format!("“{word}” may be misspelled. Did you mean: {listed}?")
            }
        }
    }

    /// Are all words of `text` spelled correctly?
    fn all_correct(&self, text: &[char]) -> bool {
        text.split(|c| *c == ' ')
            .all(|word| !word.is_empty() && is_correct(&self.dictionary, word))
    }

    /// The corrections the replacement table (REP) and [`SOUND_ALIKE`] make. `^` and `$` stand for the
    /// start and end of the word and `_` for a space. Unlike the ranking in harper-core this
    /// also finds built words and phrases.
    fn replacements(&self, word: &[char]) -> Vec<Vec<char>> {
        let text: String = word.iter().collect();
        let mut found = Vec::new();
        let table = crate::spell::replacements()
            .iter()
            .map(|(from, to)| (&**from, &**to))
            .chain(SOUND_ALIKE.iter().copied());
        for (from, to) in table {
            let (pattern, at_start) = from.strip_prefix('^').map_or((from, false), |p| (p, true));
            let (pattern, at_end) = pattern
                .strip_suffix('$')
                .map_or((pattern, false), |p| (p, true));
            for (at, _) in text.match_indices(pattern) {
                let end = at + pattern.len();
                if (at_start && at != 0) || (at_end && end != text.len()) {
                    continue;
                }
                let fixed: Vec<char> = [&text[..at], &to.replace('_', " "), &text[end..]]
                    .concat()
                    .chars()
                    .collect();
                if !found.contains(&fixed) && fixed != word && self.all_correct(&fixed) {
                    found.push(fixed);
                }
            }
        }
        found
    }

    fn suggestions(&self, word: &[char]) -> Vec<String> {
        if word.len() > MAX_SUGGESTED_LEN {
            return Vec::new();
        }
        // Compared in lowercase, except where the capitals themselves are wrong.
        let small = lower(word);

        let mut found: Vec<Vec<char>> = Vec::new();
        // The same letters with other capitals: *madrid*.
        if is_correct(&self.dictionary, &capitalize(&small)) {
            found.push(capitalize(&small));
        }
        // Accents are what goes wrong most: *cancion*, *permitame*, *fué*.
        let mut accents = accent_corrections(&small, |w| is_correct(&self.dictionary, w));
        accents.sort_by_cached_key(|c| std::cmp::Reverse(frequency_class(c)));
        found.extend(accents);
        // A replacement that gives a word from the list is surer than one that gives a word
        // built from another.
        let (mut listed, built): (Vec<_>, Vec<_>) =
            self.replacements(&small).into_iter().partition(|c| {
                c.split(|c| *c == ' ')
                    .all(|w| is_listed(&self.dictionary, w))
            });
        listed.sort_by_cached_key(|c| std::cmp::Reverse(frequency_class(c)));
        // A rare word waits for the common ones that are as near.
        let (listed, rare): (Vec<_>, Vec<_>) =
            listed.into_iter().partition(|c| frequency_class(c) > 0);
        found.extend(listed);
        let mut ranked = suggest_correct_spelling_with_hints(
            &small,
            CANDIDATE_LIMIT,
            2,
            &self.dictionary,
            self.hints,
        );
        // The more common word first within each kind of edit (as harper-sk does), and the words
        // no one uses last.
        ranked.sort_by_cached_key(|c| {
            (
                frequency_class(c) == 0,
                self.hints.classify(&small, c),
                std::cmp::Reverse(frequency_class(c)),
            )
        });
        // One letter wrong in a long word is a likelier story than two.
        let (close, far): (Vec<_>, Vec<_>) = ranked
            .into_iter()
            .map(<[char]>::to_vec)
            .partition(|c| edit_distance_is_one(&small, c));
        found.extend(close);
        found.extend(rare);
        found.extend(built);
        found.extend(far);

        let capitalized = word.first().is_some_and(|c| c.is_uppercase());
        let all_caps = word.len() > 1 && word.iter().all(|c| !c.is_lowercase());
        let mut out: Vec<String> = Vec::new();
        for candidate in found {
            let spelled: String = candidate.iter().collect();
            let shown: String = if all_caps {
                spelled.to_uppercase()
            } else if capitalized {
                capitalize(&candidate).iter().collect()
            } else {
                spelled
            };
            if shown.chars().eq(word.iter().copied()) {
                continue;
            }
            // *Rosa* and *rosa* are one suggestion.
            let same = out
                .iter_mut()
                .find(|s| s.to_lowercase() == shown.to_lowercase());
            match same {
                Some(kept) if shown.chars().next().is_some_and(|c| c.is_lowercase()) => {
                    *kept = shown;
                }
                Some(_) => {}
                None => out.push(shown),
            }
            if out.len() == MAX_SUGGESTIONS {
                break;
            }
        }
        out
    }

    /// May the word at `span` be left alone? `joined_left` and `joined_right` say whether a
    /// hyphen ties it to what stands there.
    fn is_accepted(&self, source: &[char], span: Span<char>, joined: (bool, bool)) -> bool {
        let word = &source[span.start..span.end];
        let small: String = lower(word).iter().collect();
        let after_number = span.start > 0
            && (source[span.start - 1].is_ascii_digit()
                || (source[span.start - 1] == '.'
                    && span.start > 1
                    && source[span.start - 2].is_ascii_digit()));
        // A name for a thing, not a word: `A4`, `B12`, `3D`, `G8`.
        word.iter().any(|c| c.is_ascii_digit())
            // A number: `siglo XX`.
            || word.iter().all(|c| "IVXLCDM".contains(*c))
            || UNITS.iter().any(|u| word.iter().copied().eq(u.chars()))
            || is_correct(&self.dictionary, word)
            || is_abbreviation(word)
            // The parser gave the full stop back as the end of the sentence.
            || (source.get(span.end) == Some(&'.')
                && is_abbreviation(&source[span.start..=span.end]))
            // An initial or a letter by name: `J. Pérez`, `la m`, `vitamina C`.
            || word.len() == 1
            || (after_number && AFTER_A_NUMBER.contains(&small.as_str()))
            || (joined.1
                && (OPEN_PREFIXES.contains(&small.as_str())
                    || FIRST_PARTS.contains(&small.as_str())))
    }
}

/// Is `b` one edit (a letter less, more or different, or two neighbours swapped) from `a`?
fn edit_distance_is_one(a: &[char], b: &[char]) -> bool {
    let b: Vec<char> = b.iter().flat_map(|c| c.to_lowercase()).collect();
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[start..], &b[start..]);
    match (a, b) {
        ([], [_]) | ([_], []) => true,
        ([], _) | (_, []) => false,
        ([x, a_rest @ ..], [y, b_rest @ ..]) => {
            a_rest == b_rest
                || a_rest == b
                || a == b_rest
                || matches!((a_rest, b_rest), ([x2, ar @ ..], [y2, br @ ..])
                    if x == y2 && y == x2 && ar == br)
        }
    }
}

/// Runs of words and numbers joined by hyphens: *franco-alemán*, *Covid-19*, or one word.
fn chains(tokens: &[Token]) -> Vec<Vec<&Token>> {
    let mut chains: Vec<Vec<&Token>> = Vec::new();
    let mut tied = false;
    for (i, token) in tokens.iter().enumerate() {
        let is_part = token.kind.is_word() || token.kind.is_number();
        if is_part {
            match chains.last_mut() {
                Some(chain) if tied => chain.push(token),
                _ => chains.push(vec![token]),
            }
        }
        // A hyphen ties two parts only when it touches both.
        tied = token.kind.is_hyphen()
            && i > 0
            && (tokens[i - 1].kind.is_word() || tokens[i - 1].kind.is_number());
    }
    chains
}

impl<T: Dictionary> Linter for SpanishSpellCheck<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let tokens: Vec<Token> = document.get_tokens().to_vec();
        let mut lints = Vec::new();
        for chain in chains(&tokens) {
            let whole: Span<char> = Span::new(chain[0].span.start, chain[chain.len() - 1].span.end);
            if chain.len() > 1 && is_correct(&self.dictionary, &source[whole.start..whole.end]) {
                continue;
            }
            for (i, token) in chain.iter().enumerate() {
                let joined = (i > 0, i + 1 < chain.len());
                if !token.kind.is_word() || self.is_accepted(source, token.span, joined) {
                    continue;
                }
                let word = document.get_span_content(&token.span);
                let suggestions = self.suggestions(word);
                lints.push(Lint {
                    span: token.span,
                    lint_kind: LintKind::Spelling,
                    message: self.message(&word.iter().collect::<String>(), &suggestions),
                    suggestions: suggestions
                        .iter()
                        .map(|s| Suggestion::ReplaceWith(s.chars().collect()))
                        .collect(),
                    priority: 20,
                });
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca faltas de ortografía. Admite las formas de todos los países hispanohablantes.",
            "Finds misspellings. Words of every Spanish-speaking country are accepted.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{SpanishSpellCheck, edit_distance_is_one};
    use crate::linting::testing::{assert_clean, lints};
    use crate::messages::MessageLanguage;
    use crate::spell::spanish_dictionary;

    fn rule() -> SpanishSpellCheck<std::sync::Arc<crate::spell::compact_dict::CompactDictionary>> {
        SpanishSpellCheck::new(spanish_dictionary(), MessageLanguage::Spanish)
    }

    fn flagged(text: &str) -> Vec<String> {
        let (document, lints) = lints(rule(), text);
        lints
            .iter()
            .map(|l| document.get_span_content_str(&l.span))
            .collect()
    }

    fn suggestions(word: &str) -> Vec<String> {
        rule().suggestions(&word.chars().collect::<Vec<_>>())
    }

    #[test]
    fn correct_text_is_clean() {
        for text in [
            "¿Cuándo vendrás? ¡Qué alegría! Permítame decírselo: es bellísimo.",
            "El Sr. Pérez y la Dra. Gómez viven en EE. UU. desde el s. XX.",
            "Vos tenés razón, y vosotros también tenéis vuestro coche.",
            "Las relaciones franco-alemanas y el plan político-económico del ex-ministro.",
            "Es el 3.er piso, 1.º izquierda, con vitamina C, 5 mm y una hoja A4.",
            "SÓLO él lo sabe; este y éste, solo y sólo.",
            "Vámonos, exministro: hay antirrobos y superhéroes.",
        ] {
            assert_clean(rule(), text);
        }
    }

    #[test]
    fn misspellings_are_flagged() {
        assert_eq!(flagged("Esa cancion es vieja."), ["cancion"]);
        assert_eq!(flagged("Vivo en madrid."), ["madrid"]);
        assert_eq!(flagged("Ojalá haiga pan."), ["haiga"]);
        assert_eq!(flagged("Permitame pasar."), ["Permitame"]);
    }

    #[test]
    fn the_likely_word_comes_first() {
        for (wrong, right) in [
            ("cancion", "canción"),
            ("madrid", "Madrid"),
            ("tambien", "también"),
            ("fué", "fue"),
            ("dió", "dio"),
            ("tí", "ti"),
            ("habia", "había"),
            ("Permitame", "Permítame"),
            ("sólamente", "solamente"),
            ("exáctamente", "exactamente"),
            ("vamonos", "vámonos"),
            ("kiero", "quiero"),
            ("haver", "haber"),
            ("resiclar", "reciclar"),
            ("extrangero", "extranjero"),
        ] {
            let found = suggestions(wrong);
            assert_eq!(
                found.first().map(String::as_str),
                Some(right),
                "{wrong}: {found:?}"
            );
        }
    }

    #[test]
    fn one_edit() {
        let one = |a: &str, b: &str| {
            let chars = |s: &str| s.chars().collect::<Vec<_>>();
            edit_distance_is_one(&chars(a), &chars(b))
        };
        assert!(one("casa", "cosa"));
        assert!(one("casa", "casas") && one("casas", "casa") && one("csaa", "casa"));
        assert!(!one("casa", "casa") && !one("casa", "coso"));
    }
}
