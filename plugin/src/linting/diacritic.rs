//! `SpanishDiacritic`: the accent that tells two words apart (*tu* and *tú*, *se* and *sé*), where
//! the words around leave no doubt.
//!
//! - *mi* and *si* with nothing after them: *para mi.* → *para mí.*, *claro que si* → *sí*;
//! - *tu* before a verb: *tu eres* → *tú eres*;
//! - *se* as *I know*: *no se si…* → *no sé si…*;
//! - *mas* as *more*: *nada mas* → *nada más*;
//! - *aun no* → *aún no*, *esta haciendo* → *está haciendo*.

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::spell::Dictionary;
use harper_core::{Document, Token, TokenStringExt};

use super::common::{
    clause_ends, clause_starts, like, lint, lower, previous_word, replace, words_from,
};
use crate::messages::MessageLanguage;

const PREPOSITIONS: &[&str] = &[
    "a", "de", "para", "por", "en", "sin", "sobre", "hacia", "contra",
];

/// Second person forms that are nothing else, so *tu* before them is the subject.
const SECOND_PERSON: &[&str] = &[
    "eres",
    "tienes",
    "sabes",
    "puedes",
    "quieres",
    "vas",
    "estás",
    "has",
    "haces",
    "dices",
    "crees",
    "debes",
    "vienes",
    "sales",
    "serás",
    "fuiste",
    "eras",
    "estabas",
    "tenías",
    "podías",
    "querías",
    "sabías",
    "tendrás",
    "podrás",
    "harás",
    "dirás",
    "hiciste",
    "dijiste",
    "tuviste",
    "piensas",
    "conoces",
    "necesitas",
    "hablas",
    "vives",
    "me",
    "te",
    "también",
    "mismo",
    "misma",
];

/// Before *mas* these leave only *more*.
const BEFORE_MORE: &[&str] = &[
    "nada", "mucho", "mucha", "muchos", "muchas", "poco", "algo", "vez", "los", "las", "lo", "la",
    "el", "nadie", "ni", "cuanto", "cuánto", "es", "son", "una", "uno", "dos",
];

pub struct SpanishDiacritic<T: Dictionary> {
    dictionary: T,
    language: MessageLanguage,
}

impl<T: Dictionary> SpanishDiacritic<T> {
    pub fn new(dictionary: T, language: MessageLanguage) -> Self {
        Self {
            dictionary,
            language,
        }
    }

    fn is_gerund(&self, word: &str) -> bool {
        ["ando", "iendo", "yendo"].iter().any(|e| word.ends_with(e))
            && self
                .dictionary
                .get_word_metadata_str(word)
                .is_some_and(|m| m.is_verb())
    }

    /// What the word at `at` should be, if the words around it leave no doubt.
    fn corrected(&self, document: &Document, tokens: &[Token], at: usize) -> Option<&'static str> {
        let (_, [word, next, after]) = words_from::<3>(document, tokens, at);
        let before = previous_word(tokens, at)
            .map(|i| lower(document, &tokens[i]))
            .unwrap_or_default();
        let (before, next) = (before.as_str(), next.as_str());
        let last = || clause_ends(tokens, at);
        match word.as_str() {
            // *En mi* may be the key of E.
            "mi" if PREPOSITIONS.contains(&before)
                && before != "en"
                && (last() || ["me", "también", "misma"].contains(&next)) =>
            {
                Some("mí")
            }
            "si" if (last() && (before == "que" || before == "eso" || before == "pero"))
                || (PREPOSITIONS.contains(&before)
                    && ["mismo", "misma", "mismos", "mismas"].contains(&next)) =>
            {
                Some("sí")
            }
            "tu" if SECOND_PERSON.contains(&next)
                // *Tu te…*: a cup of tea.
                && !(["me", "te"].contains(&next) && after.is_empty()) =>
            {
                Some("tú")
            }
            "se" if (["no", "yo", "ya"].contains(&before)
                && [
                    "si", "qué", "cómo", "dónde", "quién", "cuándo", "cuál", "cuánto",
                ]
                .contains(&next))
                || (before == "no"
                    && next == "que"
                    && ["hacer", "decir", "pensar"].contains(&after.as_str()))
                || (["no", "lo", "ya"].contains(&before) && last()) =>
            {
                Some("sé")
            }
            "mas" if BEFORE_MORE.contains(&before) => Some("más"),
            "aun" if next == "no" && !self.is_gerund(&after) => Some("aún"),
            // *Esta, siendo la última, …*
            "esta" if self.is_gerund(next) && !(next == "siendo" && clause_starts(tokens, at)) => {
                Some("está")
            }
            _ => None,
        }
    }
}

impl<T: Dictionary> Linter for SpanishDiacritic<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let Some(fixed) = self.corrected(document, sentence, at) else {
                    continue;
                };
                let written = document.get_span_content(&sentence[at].span);
                let message = match self.language {
                    MessageLanguage::Spanish => format!("Aquí se escribe con tilde: «{fixed}»."),
                    MessageLanguage::English => {
                        format!("This word takes an accent here: “{fixed}”.")
                    }
                };
                lints.push(lint(
                    sentence[at].span,
                    LintKind::Spelling,
                    message,
                    vec![replace(&like(written, fixed))],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca la tilde que falta en «tú», «mí», «sí», «sé», «más», «aún» y «está».",
            "Finds the accent missing from “tú”, “mí”, “sí”, “sé”, “más”, “aún” and “está”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDiacritic;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;
    use crate::spell::spanish_dictionary;

    #[test]
    fn diacritics() {
        let rule = || SpanishDiacritic::new(spanish_dictionary(), MessageLanguage::Spanish);
        for (wrong, right) in [
            ("Es para mi.", "Es para mí."),
            ("A mi me gusta.", "A mí me gusta."),
            ("Claro que si, vamos.", "Claro que sí, vamos."),
            ("Lo hizo por si mismo.", "Lo hizo por sí mismo."),
            ("Tu eres mi amigo.", "Tú eres mi amigo."),
            ("No se si vendrá.", "No sé si vendrá."),
            ("No lo se.", "No lo sé."),
            ("No quiero nada mas.", "No quiero nada más."),
            ("Aun no ha llegado.", "Aún no ha llegado."),
            ("Ella esta trabajando.", "Ella está trabajando."),
        ] {
            assert_fix(rule(), wrong, right);
        }
        for text in [
            "Es para mi hermano, por si llueve.",
            "Tu casa y tu perro.",
            "No se sabe si vendrá; ya se fue.",
            "Lo dijo, mas nadie lo oyó.",
            "Aun no siendo rico, ayuda.",
            "Esta vivienda, esta mañana.",
            "Aun así, no vino.",
            "Yo se lo dije.",
            "Una sonata en mi.",
            "Esta siendo la última, la bebió.",
            "Dijo que si \"Todo\" gusta, vuelve.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
